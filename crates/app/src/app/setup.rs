//! Checks in the background whether Claude Code and git are ready, and keeps
//! people from starting workers that can't work.

use std::sync::mpsc::{Receiver, channel};

use dibs_core::{Status, Store};
use dibs_runner::ready::Ready;
use egui::Context;

use super::{App, BoardData};

/// You have read what workers do.
const KNOWS: &str = "knows_workers";

pub struct Setup {
    pub found: Option<Ready>,
    looking: Option<Receiver<Ready>>,
    /// The Help window is open.
    pub open: bool,
    /// The project you pressed Start for, while dibs explains what that does.
    pub first_start: Option<i64>,
}

impl Setup {
    pub fn new(ctx: &Context) -> Self {
        let mut s = Self { found: None, looking: None, open: false, first_start: None };
        s.look(ctx);
        s
    }

    pub fn look(&mut self, ctx: &Context) {
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            let _ = tx.send(Ready::look());
            ctx.request_repaint();
        });
        self.looking = Some(rx);
    }

    pub fn is_looking(&self) -> bool {
        self.looking.is_some()
    }

    /// Opens Help by itself when Claude can't work.
    pub fn refresh(&mut self) {
        if let Some(found) = self.looking.as_ref().and_then(|rx| rx.try_recv().ok()) {
            self.open |= !found.can_work();
            self.found = Some(found);
            self.looking = None;
        }
    }

    /// Until the check is done, assume it's fine.
    fn blocked(&self) -> bool {
        self.found.as_ref().is_some_and(|f| !f.can_work())
    }
}

/// Anyone with a finished card has seen workers at work.
fn knows(store: &Store, data: &BoardData) -> bool {
    store.setting(KNOWS).ok().flatten().is_some() || data.all.values().flatten().any(|c| c.status == Status::Done)
}

impl App {
    /// False when Claude isn't ready. Help then says what to do.
    pub(super) fn claude_is_ready(&mut self) -> bool {
        self.setup.open |= self.setup.blocked();
        !self.setup.blocked()
    }

    pub(super) fn start_workers(&mut self, project: i64) -> anyhow::Result<()> {
        if !self.claude_is_ready() {
            return Ok(());
        }
        if !knows(&self.store, &self.data) {
            self.setup.first_start = Some(project);
            return Ok(());
        }
        self.store.set_running(project, true)
    }

    pub(super) fn understood(&mut self) -> anyhow::Result<()> {
        self.store.set_setting(KNOWS, "1")?;
        match self.setup.first_start.take() {
            Some(project) => self.store.set_running(project, true),
            None => Ok(()),
        }
    }
}
