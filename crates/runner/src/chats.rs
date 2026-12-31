//! Keeps at most one planner reply going per project.

use std::{
    collections::HashMap,
    path::PathBuf,
    sync::{Arc, Mutex, atomic::Ordering},
    thread::{self, JoinHandle},
};

use dibs_core::{Store, snapshot::Planning, time::now};

use crate::{chat, leash::Leash};

/// Every busy planner, for the window to show.
pub type Activity = Arc<Mutex<HashMap<i64, Planning>>>;

pub struct Chats {
    db: PathBuf,
    activity: Activity,
    busy: HashMap<i64, (Arc<Leash>, JoinHandle<()>)>,
}

impl Chats {
    pub fn new(db: PathBuf, activity: Activity) -> Self {
        Self { db, activity, busy: HashMap::new() }
    }

    /// Clear up finished replies and answer whoever is waiting. `done` is
    /// called from the reply's thread when it ends.
    pub fn tick(&mut self, store: &Store, done: impl Fn() + Clone + Send + 'static) -> anyhow::Result<()> {
        self.busy.retain(|_, (_, thread)| !thread.is_finished());
        for project in store.planners_wanted()? {
            if self.busy.contains_key(&project) {
                continue;
            }
            let leash = Arc::new(Leash::default());
            let (l, db, activity, done) = (leash.clone(), self.db.clone(), self.activity.clone(), done.clone());
            let since = now();
            let thread = thread::spawn(move || {
                // Even a panic must clear the "Thinking" sign.
                let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                    Store::open(&db).and_then(|store| {
                        chat::reply(&store, project, &l, |s| {
                            activity.lock().unwrap().insert(project, Planning { doing: s.to_string(), since });
                        })
                    })
                }));
                activity.lock().unwrap().remove(&project);
                done();
            });
            self.busy.insert(project, (leash, thread));
        }
        Ok(())
    }

    pub fn stop(&self, project: i64) {
        if let Some((leash, _)) = self.busy.get(&project) {
            leash.stopped.store(true, Ordering::SeqCst);
            leash.pull();
        }
    }

    pub fn close(self) {
        for (leash, _) in self.busy.values() {
            leash.closing.store(true, Ordering::SeqCst);
            leash.pull();
        }
        for (_, thread) in self.busy.into_values() {
            let _ = thread.join();
        }
    }
}
