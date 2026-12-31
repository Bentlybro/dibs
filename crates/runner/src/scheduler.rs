//! The loop that hands cards to workers.

use std::{
    collections::{HashMap, HashSet},
    ops::Deref,
    path::PathBuf,
    sync::{
        Arc, Mutex,
        atomic::Ordering,
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    thread::{self, JoinHandle},
    time::Duration,
};

use dibs_core::{Mode, NeedsReason, Store, snapshot::Planning, time::now};

use crate::{
    accept,
    chats::{Activity, Chats},
    leash::Leash,
    run,
    slots::{self, Busy},
};

/// Workers across all projects together, to go easy on the PC and your limits.
const MAX_TOTAL: usize = 4;
const TICK: Duration = Duration::from_secs(1);

enum Msg {
    Stop(i64),
    Accept(i64),
    Ended(i64),
    StopPlanner(i64),
    /// Something changed; look at the board now, not at the next tick.
    Wake,
    Close,
}

/// The workers. Dropping this stops them; their cards stay in Doing and pick
/// up where they were next time.
pub struct Runner {
    handle: Handle,
    thread: Option<JoinHandle<()>>,
}

/// Talks to the workers. Anyone may hold a copy; it doesn't keep them running.
#[derive(Clone)]
pub struct Handle {
    tx: Sender<Msg>,
    live: Arc<Mutex<HashSet<i64>>>,
    planners: Activity,
}

impl Runner {
    pub fn start(db: PathBuf) -> anyhow::Result<Self> {
        let store = Store::open(&db)?;
        let (tx, rx) = mpsc::channel();
        let live = Arc::new(Mutex::new(HashSet::new()));
        store.note_lost_replies()?;
        let planners = Activity::default();
        let chats = Chats::new(db.clone(), planners.clone());
        let lane = Loop { store, db, tx: tx.clone(), live: live.clone(), busy: HashMap::new(), chats };
        let thread = thread::spawn(move || lane.run(rx));
        Ok(Self { handle: Handle { tx, live, planners }, thread: Some(thread) })
    }

    pub fn handle(&self) -> Handle {
        self.handle.clone()
    }
}

impl Deref for Runner {
    type Target = Handle;

    fn deref(&self) -> &Handle {
        &self.handle
    }
}

impl Handle {
    /// Cards with an agent on them right now.
    pub fn live(&self) -> HashSet<i64> {
        self.live.lock().unwrap().clone()
    }

    /// What this project's planner is doing, if it is busy.
    pub fn planner(&self, project: i64) -> Option<String> {
        self.planners.lock().unwrap().get(&project).map(|p| p.doing.clone())
    }

    /// Every busy planner and what it is doing.
    pub fn planners(&self) -> Vec<(i64, Planning)> {
        let mut all: Vec<_> = self.planners.lock().unwrap().iter().map(|(id, p)| (*id, p.clone())).collect();
        all.sort_by_key(|(id, _)| *id);
        all
    }

    pub fn stop_planner(&self, project: i64) {
        let _ = self.tx.send(Msg::StopPlanner(project));
    }

    pub fn wake(&self) {
        let _ = self.tx.send(Msg::Wake);
    }

    pub fn stop_card(&self, id: i64) {
        let _ = self.tx.send(Msg::Stop(id));
    }

    /// Merge and finish a card. Problems show up in the card's story.
    pub fn accept(&self, id: i64) {
        let _ = self.tx.send(Msg::Accept(id));
    }
}

impl Drop for Runner {
    fn drop(&mut self) {
        let _ = self.handle.tx.send(Msg::Close);
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}

struct Active {
    busy: Busy,
    leash: Arc<Leash>,
    thread: JoinHandle<()>,
}

struct Loop {
    store: Store,
    db: PathBuf,
    tx: Sender<Msg>,
    live: Arc<Mutex<HashSet<i64>>>,
    busy: HashMap<i64, Active>,
    chats: Chats,
}

impl Loop {
    fn run(mut self, rx: Receiver<Msg>) {
        loop {
            match rx.recv_timeout(TICK) {
                Ok(Msg::Stop(id)) => self.stop(id),
                Ok(Msg::Accept(id)) => {
                    let _ = accept::accept(&self.store, id, "you");
                }
                Ok(Msg::Ended(id)) => {
                    if let Some(a) = self.busy.remove(&id) {
                        let _ = a.thread.join();
                    }
                }
                Ok(Msg::Close) | Err(RecvTimeoutError::Disconnected) => return self.close(),
                Ok(Msg::StopPlanner(project)) => self.chats.stop(project),
                Ok(Msg::Wake) | Err(RecvTimeoutError::Timeout) => {}
            }
            // A busy board file is not worth crashing over; try again next tick.
            let _ = self.store.offer_try_outs();
            let _ = self.start_ready();
            let tx = self.tx.clone();
            let _ = self.chats.tick(&self.store, move || drop(tx.send(Msg::Wake)));
            *self.live.lock().unwrap() = self.busy.keys().copied().collect();
        }
    }

    fn stop(&self, id: i64) {
        match self.busy.get(&id) {
            Some(a) => {
                a.leash.stopped.store(true, Ordering::SeqCst);
                a.leash.pull();
            }
            // Waiting for a slot, so there is no process to end.
            None => {
                let _ = self.store.to_you(id, NeedsReason::Stopped, "You stopped this one. Send a message to carry on.");
            }
        }
    }

    fn start_ready(&mut self) -> anyhow::Result<()> {
        if self.store.usage().over(self.store.pause_at(), now()).is_some() {
            return Ok(());
        }
        let ready = self.store.runnable()?;
        if ready.is_empty() {
            return Ok(());
        }
        let projects = self.store.projects()?;
        let limits: HashMap<i64, i64> = projects.iter().map(|p| (p.id, p.worker_limit())).collect();
        let mut busy: HashMap<i64, Busy> = self.busy.iter().map(|(id, a)| (*id, a.busy.clone())).collect();
        let running = busy.len();
        for p in &projects {
            for c in self.store.cards(p.id)?.into_iter().filter(|c| c.held) {
                // Your own session is on it: it takes up its programs, and the
                // folder too when cards share that.
                let project = if p.mode == Mode::Shared { p.id } else { 0 };
                busy.insert(c.id, Busy { project, uses: c.uses });
            }
        }
        for id in slots::pick(&ready, &busy, |p| limits.get(&p).copied().unwrap_or(0), MAX_TOTAL + busy.len() - running) {
            if let Some(card) = ready.iter().find(|c| c.id == id) {
                self.launch(id, Busy { project: card.project_id, uses: card.uses.clone() });
            }
        }
        Ok(())
    }

    fn launch(&mut self, id: i64, busy: Busy) {
        let leash = Arc::new(Leash::default());
        let (l, db, tx) = (leash.clone(), self.db.clone(), self.tx.clone());
        let thread = thread::spawn(move || {
            // Even a panic must free the slot.
            let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                Store::open(&db).and_then(|store| run::run(&store, id, &l))
            }));
            let _ = tx.send(Msg::Ended(id));
        });
        self.busy.insert(id, Active { busy, leash, thread });
    }

    fn close(self) {
        self.chats.close();
        for a in self.busy.values() {
            a.leash.closing.store(true, Ordering::SeqCst);
            a.leash.pull();
        }
        for (_, a) in self.busy {
            let _ = a.thread.join();
        }
    }
}
