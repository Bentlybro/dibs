//! What the buttons of the Dreamports window do.

use std::path::{Path, PathBuf};

use anyhow::ensure;
use dibs_core::{dreamport::{self, Start}, paths, steam};
use egui::Context;

use super::{App, older::Then};
use crate::ui::dreamport::{Ask, DreamportDraft};

impl App {
    pub(super) fn dreamport(&mut self, ctx: &Context, ask: Ask) -> anyhow::Result<()> {
        if let Ask::Open = ask {
            self.folders = None;
            self.dreamport = Some(DreamportDraft::new(steam::games(), self.store.dreamport_worlds()?, self.store.dreamport_docs()?));
            return Ok(());
        }
        let Some(d) = &mut self.dreamport else { return Ok(()) };
        match ask {
            Ask::Open => {}
            Ask::Close => self.dreamport = None,
            Ask::World => {
                if let Some(dir) = folder("Pick the Unity project", d.worlds.as_deref()) {
                    let dir = paths::normalize(&dir);
                    ensure!(dreamport::is_unity(&dir), "There is no Unity project in {}.", dir.display());
                    d.choose_world(&dir);
                }
            }
            Ask::GameFolder => {
                if let Some(dir) = folder("Pick the game's folder", None) {
                    d.choose_game(steam::game_at(&dir, &d.games));
                }
            }
            Ask::GameFile => {
                let mut pick = rfd::FileDialog::new().set_title("Pick the game's program");
                if cfg!(windows) {
                    pick = pick.add_filter("Programs", &["exe"]);
                }
                if let Some(exe) = pick.pick_file() {
                    d.choose_game(steam::game_at(&exe, &d.games));
                }
            }
            Ask::Folder => {
                if let Some(dir) = folder("Pick an empty folder, a Unity project, or the folder your worlds are in", d.worlds.as_deref()) {
                    d.put_in(&paths::normalize(&dir));
                }
            }
            Ask::Docs => {
                if let Some(dir) = folder("Pick your Dreamport docs folder", d.docs.as_deref()) {
                    d.docs = Some(paths::normalize(&dir));
                    d.find_older();
                }
            }
            Ask::Start => {
                if let Some(start) = d.ready() {
                    if start.session.is_some()
                        && let Some(p) = self.store.project_at(&start.folder)?
                    {
                        ensure!(self.runner.planner(p.id).is_none(), "The planner of {} is still answering. Stop it first.", p.name);
                    }
                    let chats = d.older.chosen();
                    if chats.is_empty() {
                        self.begin_dreamport(&start)?;
                    } else {
                        self.read_chats(ctx, chats, Then::Dreamport(Box::new(start)));
                    }
                }
            }
        }
        Ok(())
    }

    pub(super) fn begin_dreamport(&mut self, start: &Start) -> anyhow::Result<()> {
        let p = self.store.start_dreamport(start)?;
        self.dreamport = None;
        self.data.open_project(&self.store, p.id)?;
        self.chat_open = true;
        self.runner.wake();
        Ok(())
    }
}

fn folder(title: &str, from: Option<&Path>) -> Option<PathBuf> {
    let dialog = rfd::FileDialog::new().set_title(title);
    match from {
        Some(dir) => dialog.set_directory(dir),
        None => dialog,
    }
    .pick_folder()
}
