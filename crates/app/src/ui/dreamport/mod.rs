//! Dreamports: start a new one, or bring in one you already have together with
//! its Claude session.

mod form;
mod pick;
mod session;
#[cfg(test)]
mod tests;

use std::path::{Path, PathBuf};

use dibs_core::{
    chats,
    dreamport::{self, World},
    sessions::{self, SavedSession},
    steam::{self, Game},
};
use egui::Context;

use super::{icons, older::{self, Older}, theme, widgets};
use crate::app::Action;

const WIDTH: f32 = 620.0;
const HEIGHT: f32 = 430.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Page {
    /// Your Unity projects.
    Worlds,
    /// The games you have installed.
    Games,
    Form,
    /// Earlier chats for the planner to read.
    Chats,
}

pub struct DreamportDraft {
    pub page: Page,
    pub search: String,
    pub games: Vec<Game>,
    /// Unity projects in the folder your worlds are in.
    pub found: Vec<World>,
    pub worlds: Option<PathBuf>,

    pub name: String,
    pub game: Option<PathBuf>,
    /// Where the project is, or will be.
    pub folder: Option<PathBuf>,
    pub docs: Option<PathBuf>,
    pub extra: String,
    /// Claude sessions in that folder, and the one to carry on.
    pub sessions: Vec<SavedSession>,
    pub session: Option<String>,
    pub older: Older,
}

impl DreamportDraft {
    pub fn new(games: Vec<Game>, worlds: Option<PathBuf>, docs: Option<PathBuf>) -> Self {
        Self {
            page: Page::Games,
            search: String::new(),
            found: worlds.as_deref().map(dreamport::worlds_in).unwrap_or_default(),
            games,
            worlds,
            name: String::new(),
            game: None,
            folder: None,
            docs,
            extra: String::new(),
            sessions: Vec::new(),
            session: None,
            older: Older::default(),
        }
    }

    /// Lists the earlier chats again. What you ticked stays ticked.
    pub fn find_older(&mut self) {
        let Some(folder) = &self.folder else { return };
        let game = self.game.as_deref().and_then(Path::file_name).unwrap_or_default().to_string_lossy();
        let picked = std::mem::take(&mut self.older.picked);
        self.older = Older { picked, ..Older::new(chats::older(folder, &game, self.docs.as_deref())) };
    }

    pub fn existing(&self) -> bool {
        self.folder.as_deref().is_some_and(dreamport::is_unity)
    }

    pub fn choose_game(&mut self, game: Game) {
        self.game = Some(game.path);
        self.page = Page::Form;
        // A project you already have keeps its name and place.
        if !self.existing() {
            self.name = game.name;
            self.folder = self.worlds.as_deref().map(|w| dreamport::folder_for(w, &self.name));
        }
        self.find_older();
    }

    pub fn choose_world(&mut self, dir: &Path) {
        let name = dir.file_name().unwrap_or(dir.as_os_str()).to_string_lossy();
        self.game = steam::guess(&name, &self.games).map(|g| g.path.clone());
        self.name = name.into_owned();
        self.page = Page::Form;
        self.put_in(dir);
    }

    pub fn put_in(&mut self, dir: &Path) {
        let folder = dreamport::folder_for(dir, &self.name);
        self.sessions = sessions::saved(&folder);
        // The one you used last is almost always the one you mean.
        self.session = self.sessions.first().filter(|_| dreamport::is_unity(&folder)).map(|s| s.id.clone());
        self.folder = Some(folder);
        self.find_older();
    }

    /// Everything there is to know, once it is all filled in.
    pub fn ready(&self) -> Option<dreamport::Start> {
        Some(dreamport::Start {
            name: Some(self.name.trim()).filter(|n| !n.is_empty())?.into(),
            game: self.game.clone()?,
            folder: self.folder.clone()?,
            docs: self.docs.clone(),
            extra: self.extra.clone(),
            session: self.session.clone(),
        })
    }
}

fn chats_page(ui: &mut egui::Ui, d: &mut DreamportDraft) {
    ui.label(egui::RichText::new("Older chats").font(theme::bold(20.0)));
    ui.label(widgets::faint("Tick the ones about this project. The planner reads what was said in them. The chats themselves stay as they are."));
    ui.add_space(6.0);
    older::show(ui, &mut d.older, HEIGHT - 90.0);
    ui.add_space(8.0);
    if ui.button("Done").clicked() {
        d.page = Page::Form;
    }
}

/// What the buttons in here ask for.
pub enum Ask {
    Open,
    Close,
    /// An existing project somewhere else.
    World,
    /// The game isn't on Steam.
    GameFolder,
    GameFile,
    Folder,
    Docs,
    Start,
}

pub fn show(ctx: &Context, d: &mut DreamportDraft, actions: &mut Vec<Action>) {
    let modal = widgets::dialog("dreamport").show(ctx, |ui| {
        ui.set_width(WIDTH);
        match d.page {
            Page::Form => form::show(ui, d, actions),
            Page::Chats => chats_page(ui, d),
            _ => pick::show(ui, d, actions),
        }
    });
    if modal.should_close() {
        actions.push(Action::Dreamport(Ask::Close));
    }
}
