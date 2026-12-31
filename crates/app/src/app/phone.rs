//! Keeps the phone link running while it is switched on.

use dibs_core::{Store, paths};
use dibs_remote::Remote;
use dibs_runner::Handle;

use super::App;
use crate::ui::phone::Link;

const ON: &str = "phone_on";

/// Start the link if it was left on.
pub fn at_start(store: &Store, runner: &Handle) -> anyhow::Result<Option<Remote>> {
    if store.setting(ON)?.as_deref() != Some("1") {
        return Ok(None);
    }
    Remote::start(paths::db_file(), runner.clone()).map(Some)
}

impl App {
    pub(super) fn phone_link(&mut self, on: bool) -> anyhow::Result<()> {
        self.remote = None;
        if on {
            self.remote = Some(Remote::start(paths::db_file(), self.runner.handle())?);
        }
        self.store.set_setting(ON, if on { "1" } else { "0" })?;
        self.open_phone();
        Ok(())
    }

    /// Show the dialog, with a new code if the link is on.
    pub(super) fn open_phone(&mut self) {
        self.phone = Some(self.remote.as_ref().map(Remote::open_pairing).unwrap_or_default());
    }

    pub(super) fn close_phone(&mut self) {
        self.phone = None;
        if let Some(r) = &self.remote {
            r.close_pairing();
        }
    }

    pub(super) fn link<'a>(&self, code: &'a str) -> Link<'a> {
        match &self.remote {
            None => Link::Off,
            Some(r) if r.is_pairing() => Link::Pairing(code),
            Some(_) => Link::Paired,
        }
    }
}
