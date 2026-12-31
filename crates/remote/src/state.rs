use std::sync::{Mutex, MutexGuard};

use dibs_core::Store;
use dibs_runner::Handle;

use crate::{board::Boards, pairing::Pairing};

/// What every request can reach.
pub struct State {
    store: Mutex<Store>,
    pub runner: Handle,
    pub boards: Boards,
    pub pairing: Pairing,
    pub port: u16,
    pub fingerprint: String,
}

impl State {
    pub fn new(store: Store, runner: Handle, port: u16, fingerprint: String) -> Self {
        let (boards, pairing) = Default::default();
        Self { store: Mutex::new(store), runner, boards, pairing, port, fingerprint }
    }

    /// Requests take turns, so two copies of one request can't both run.
    pub fn store(&self) -> MutexGuard<'_, Store> {
        self.store.lock().unwrap_or_else(|e| e.into_inner())
    }
}
