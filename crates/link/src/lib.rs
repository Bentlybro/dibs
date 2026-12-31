//! Shows and works the board of dibs on another PC.
//!
//! A thread keeps a copy of that board fresh. The window draws the copy, and
//! what you press is sent over and done there.

mod act;
mod follow;
mod pc;
mod pictures;
mod pin;
mod reach;
mod wire;

use std::sync::{Arc, Mutex, MutexGuard};

use dibs_core::snapshot::{Mirror, Open};

pub use act::Words;
pub use pc::{Invite, Pc};
pub use wire::{Refused, Wire};

#[derive(Clone, Debug, PartialEq)]
pub enum State {
    Connecting,
    Online,
    /// And why.
    Offline(String),
    /// It no longer lets this PC in.
    Forgotten,
}

/// Something you did that didn't get through.
pub struct Failed {
    pub why: String,
    /// What you wrote, so it isn't lost.
    pub words: Option<Words>,
}

struct Shared {
    /// Goes up when you open something else, so older followers stop.
    turn: u64,
    open: Open,
    state: State,
    news: Option<Mirror>,
    failed: Vec<Failed>,
}

type Wake = Arc<dyn Fn() + Send + Sync>;

#[derive(Clone)]
struct Line {
    wire: Arc<Wire>,
    shared: Arc<Mutex<Shared>>,
    /// Tells the window there is something new to draw.
    wake: Wake,
}

impl Line {
    fn shared(&self) -> MutexGuard<'_, Shared> {
        self.shared.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// Follows one PC until dropped.
pub struct Link(Line);

impl Link {
    pub fn start(pc: &Pc, wake: impl Fn() + Send + Sync + 'static) -> anyhow::Result<Self> {
        let shared = Shared { turn: 0, open: Open::default(), state: State::Connecting, news: None, failed: Vec::new() };
        let line = Line { wire: Arc::new(Wire::new(pc)?), shared: Arc::new(Mutex::new(shared)), wake: Arc::new(wake) };
        follow::start(&line);
        Ok(Self(line))
    }

    /// Say what is on screen. Its chat and events come along from then on.
    pub fn open(&self, project: Option<i64>, card: Option<i64>) {
        let open = Open { project, card, after: 0 };
        let mut s = self.0.shared();
        if s.open == open {
            return;
        }
        s.open = open;
        s.news = None;
        s.turn += 1;
        drop(s);
        follow::start(&self.0);
    }

    /// The newest copy, if there is one you haven't had.
    pub fn news(&self) -> Option<Mirror> {
        self.0.shared().news.take()
    }

    pub fn state(&self) -> State {
        self.0.shared().state.clone()
    }

    pub fn failed(&self) -> Vec<Failed> {
        std::mem::take(&mut self.0.shared().failed)
    }

    /// Have something done there. See `Act` in dibs-remote for what it knows.
    pub fn act(&self, act: serde_json::Value, words: Option<Words>) {
        act::send(self.0.clone(), act, words);
    }

    /// Ask for something that isn't on the board, such as a card's changes.
    /// Takes as long as it takes, so not on the window's thread.
    pub fn asker(&self) -> Arc<Wire> {
        self.0.wire.clone()
    }
}

impl Drop for Link {
    fn drop(&mut self) {
        self.0.shared().turn += 1;
    }
}
