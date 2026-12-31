//! The whole board as one piece of JSON, kept until something changes.

mod card;
mod chat;
mod limits;
mod look;
mod project;

use std::{
    collections::HashSet,
    sync::{
        Arc, Mutex,
        atomic::{AtomicU64, Ordering},
    },
};

use dibs_core::Store;
use dibs_runner::Handle;
use serde::Serialize;

use crate::{address, auth, phone_app};
pub use card::state_of;
pub use chat::{LineLook, line};

/// One look at the board. `rev` changes whenever anything in it does.
#[derive(Clone, Serialize)]
pub struct Look {
    pub rev: String,
    board: Arc<look::Board>,
}

#[derive(PartialEq)]
pub struct Key {
    version: i64,
    ours: u64,
    live: HashSet<i64>,
    planning: Vec<i64>,
    app: Option<u32>,
}

#[derive(Default)]
pub struct Boards {
    last: Mutex<Option<(Key, Look)>>,
    ours: AtomicU64,
}

impl Boards {
    /// Our own writes don't show up as a new version of the file, so say so.
    pub fn changed(&self) {
        self.ours.fetch_add(1, Ordering::SeqCst);
    }

    /// Quick to get, and different as soon as the board may be.
    pub fn key(&self, store: &Store, runner: &Handle) -> Key {
        Key {
            version: store.data_version(),
            ours: self.ours.load(Ordering::SeqCst),
            live: runner.live(),
            planning: runner.planners().into_iter().map(|(id, _)| id).collect(),
            app: phone_app::newest().map(|(version, _)| version),
        }
    }

    pub fn look(&self, store: &Store, runner: &Handle) -> anyhow::Result<Look> {
        let key = self.key(store, runner);
        let mut last = self.last.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((k, look)) = &*last
            && *k == key
        {
            return Ok(look.clone());
        }
        let board = look::board(store, &key.live, &key.planning, address::all(), key.app)?;
        let look = Look { rev: auth::rev(&board)?, board: Arc::new(board) };
        *last = Some((key, look.clone()));
        Ok(look)
    }
}
