use std::path::{Path, PathBuf};

use anyhow::ensure;
use dibs_core::{NewCard, Status, git, images, paths, sessions};
use egui::{Context, ViewportCommand};

use super::{
    App,
    older::Then,
    pictures::{self, Target},
    report,
    terminal,
};
use crate::ui::{dreamport::Ask, sessions::Sessions, settings::SettingsDraft};

/// Everything a click can ask for.
pub enum Action {
    /// Offer the folders you use Claude in.
    AddProject,
    CloseAddProject,
    /// Add one of those, and stay for more.
    AddThis(PathBuf),
    /// Look for a folder yourself.
    AddFolder,
    /// A button in the New Dreamport window.
    Dreamport(Ask),
    RemoveProject(i64),
    /// Where the box sends to while every project is on screen.
    Aim(i64),
    OpenProject(i64),
    /// Open a card from the view of all projects.
    OpenCard(i64, i64),
    ShowAll,
    /// Look at another PC's board, or back at this one's.
    Look(Option<usize>),
    /// The window that connects to other PCs.
    OpenConnect,
    CloseConnect,
    Connect,
    ForgetPc(usize),
    SetRunning(i64, bool),
    /// Send what is in the box to the planner.
    Send,
    /// Put what is in the box straight in Ideas.
    SaveIdea,
    StopPlanner,
    NewChat,
    ShowChat(bool),
    /// Hide the list of projects, or bring it back.
    ToggleSidebar,
    /// Fold a column to a strip, or open it again.
    Fold(Status),
    PickPictures(Target),
    ViewPicture(String),
    OpenSessions,
    CloseSessions,
    /// Let the planner read the older chats you ticked.
    GiveChats,
    /// Tell the planner what you decided.
    Answer(i64, String),
    SkipQuestion { id: i64, project: i64 },
    /// You read what happened while you were away.
    SeenAway,
    StopReading,
    /// Carry on with this Claude session in the chat, as a copy.
    ContinueHere(String),
    /// Resume it in a terminal, with the board added.
    ContinueInTerminal(String),
    PlannerInTerminal,
    Select(Option<i64>),
    Move(i64, Status),
    /// Pick a card, to do something with several at once.
    Mark { card: i64, range: bool },
    MoveMarked(Status),
    ClearMarks,
    ArchiveDone(i64),
    /// Send what is in the card's reply box.
    Reply(i64),
    CarryOn(i64),
    Accept(i64),
    Stop(i64),
    /// Hand a card your own session took back to the workers.
    GiveBack(i64),
    LoadDiff,
    OpenSettings,
    CloseSettings,
    /// Choose the docs folder for the project in Settings.
    PickDocs,
    /// Where the game of this Dreamport is now.
    PickGame,
    /// Have the planner turn a rough idea into a proper card.
    WriteUp(i64),
    OpenPhone,
    ClosePhone,
    PhoneLink(bool),
    ForgetPhone(i64),
    DismissProblem,
    /// What is ready, how it works, and how to report a problem.
    OpenHelp,
    CloseHelp,
    CheckAgain,
    /// Write a problem report and open it.
    Report,
    /// You read what workers do, so start them.
    Understood,
    NotYet,
    CancelClose,
    Close,
}

impl App {
    pub(super) fn apply(&mut self, ctx: &Context, action: Action) -> anyhow::Result<()> {
        let result = match self.at {
            Some(at) => self.run_far(ctx, at, action),
            None => self.run(ctx, action),
        };
        self.data.stale();
        result
    }

    pub(super) fn run(&mut self, ctx: &Context, action: Action) -> anyhow::Result<()> {
        let project = self.data.project().cloned();
        match action {
            Action::AddFolder => {
                if let Some(dir) = rfd::FileDialog::new().set_title("Pick a project folder").pick_folder() {
                    let p = self.store.add_project(&dir)?;
                    self.folders = None;
                    self.data.open_project(&self.store, p.id)?;
                }
            }
            Action::Dreamport(ask) => self.dreamport(ctx, ask)?,
            Action::AddProject => self.folders = Some(sessions::used_folders()),
            Action::CloseAddProject => self.folders = None,
            Action::AddThis(dir) => drop(self.store.add_project(&dir)?),
            Action::RemoveProject(id) => {
                let busy = self.data.all.get(&id).into_iter().flatten().any(|c| self.data.live.contains(&c.id));
                ensure!(!busy && self.runner.planner(id).is_none(), "Someone is still working on this project. Stop them first.");
                self.store.hide_project(id)?;
                self.settings = None;
                self.data.overview = true;
            }
            Action::Aim(id) => self.data.aim(&self.store, id)?,
            Action::OpenProject(id) => self.data.open_project(&self.store, id)?,
            Action::OpenCard(project, card) => {
                self.data.open_project(&self.store, project)?;
                self.detail.reset();
                self.data.select(Some(card));
            }
            Action::ShowAll => {
                self.data.select(None);
                self.data.overview = true;
            }
            Action::Look(at) => self.look(at),
            Action::OpenConnect => self.connect = Some(Default::default()),
            Action::CloseConnect => self.connect = None,
            Action::Connect => self.connect_pc(ctx),
            Action::ForgetPc(at) => self.forget_pc(at)?,
            Action::SetRunning(project, true) => self.start_workers(project)?,
            Action::SetRunning(project, false) => self.store.set_running(project, false)?,
            Action::Send => {
                if let Some(p) = project
                    && self.claude_is_ready()
                {
                    self.store.tell_planner(p.id, &self.draft.text, &self.draft.images)?;
                    self.draft = Default::default();
                    self.chat_open = true;
                    self.data.select(None);
                    // Go where the answer will be.
                    self.data.overview = false;
                    self.runner.wake();
                }
            }
            Action::SaveIdea => {
                if let Some(p) = project {
                    let words = if self.draft.text.trim().is_empty() { "Picture" } else { &self.draft.text };
                    let card = NewCard { images: self.draft.images.clone(), ..NewCard::from_thought(words) };
                    self.store.add_card(p.id, &card, "you")?;
                    self.draft = Default::default();
                }
            }
            Action::StopPlanner => {
                if let Some(p) = project {
                    self.runner.stop_planner(p.id);
                }
            }
            Action::NewChat => {
                if let Some(p) = project {
                    self.store.restart_chat(p.id, None)?;
                }
            }
            Action::ShowChat(on) => {
                // An open card is in the chat's place.
                let hidden = self.data.selected_card().is_some();
                self.data.select(None);
                self.chat_open = on || hidden;
            }
            Action::ToggleSidebar => self.data.toggle_sidebar(&self.store)?,
            Action::Fold(column) => self.data.fold(&self.store, column)?,
            Action::PickPictures(target) => self.pick_pictures(target)?,
            Action::ViewPicture(path) => pictures::view(&path)?,
            Action::OpenSessions => self.sessions = project.as_ref().map(Sessions::new),
            Action::CloseSessions => self.sessions = None,
            Action::GiveChats => {
                let chats = self.sessions.as_ref().map(|s| s.older.chosen()).unwrap_or_default();
                if let Some(p) = project.filter(|_| !chats.is_empty()) {
                    self.read_chats(ctx, chats, Then::TellPlanner(p.id));
                }
            }
            Action::Answer(question, words) => {
                self.store.answer(question, &words)?;
                self.runner.wake();
            }
            Action::SkipQuestion { id, project } => self.store.close_question(id, project)?,
            Action::SeenAway => self.away.news = None,
            Action::StopReading => self.reading = None,
            Action::ContinueHere(id) => {
                if let Some(p) = project {
                    ensure!(self.runner.planner(p.id).is_none(), "The planner is still answering. Stop it first.");
                    self.store.continue_session(p.id, &id)?;
                    self.chat_open = true;
                    self.sessions = None;
                    self.runner.wake();
                }
            }
            Action::ContinueInTerminal(id) => {
                if let Some(p) = project {
                    terminal::open(&p, &["resume", &id])?;
                    self.sessions = None;
                }
            }
            Action::PlannerInTerminal => {
                if let Some(p) = project {
                    terminal::open(&p, &["plan"])?;
                    self.sessions = None;
                }
            }
            Action::Select(id) => {
                self.data.select(id);
                self.detail.reset();
            }
            Action::Move(id, to) => self.store.move_unstarted(id, to, "you")?,
            Action::Mark { card, range } => self.data.mark(card, range),
            Action::MoveMarked(to) => {
                // An archived card can't stay open.
                if to == Status::Archived && self.data.selected_card().is_some_and(|c| self.data.marked.contains(&c.id)) {
                    self.data.select(None);
                }
                self.data.move_marked(&self.store, to)?;
            }
            Action::ClearMarks => self.data.marked.clear(),
            Action::ArchiveDone(id) => self.store.archive_done(id)?,
            Action::Reply(id) => {
                let reply = &self.detail.reply;
                self.store.reply(id, &images::mention(&reply.text, &reply.images))?;
                self.detail.reply = Default::default();
            }
            Action::CarryOn(id) => self.store.reply(id, "Carry on where you left off.")?,
            Action::Accept(id) => self.runner.accept(id),
            Action::GiveBack(id) => self.store.give_back(id)?,
            Action::Stop(id) => self.runner.stop_card(id),
            Action::LoadDiff => self.data.load_diff()?,
            Action::OpenSettings => {
                self.settings = project.map(|p| SettingsDraft {
                    can_copy: git::can_use_worktrees(Path::new(&p.path)),
                    project: p,
                    pause_at: self.store.pause_at(),
                    more: false,
                });
            }
            Action::CloseSettings => {
                if let Some(mut d) = self.settings.take() {
                    if d.project.base_branch.trim().is_empty() {
                        // Left empty: keep the branch it had.
                        d.project.base_branch = self.store.project(d.project.id)?.base_branch;
                    }
                    self.store.save_project(&d.project)?;
                    self.store.set_setting("pause_at", &d.pause_at.to_string())?;
                }
            }
            Action::PickDocs => {
                if let Some(d) = &mut self.settings
                    && let Some(dir) = rfd::FileDialog::new().set_title("Pick the docs folder").pick_folder()
                {
                    d.project.docs = paths::normalize(&dir).to_string_lossy().into();
                }
            }
            Action::PickGame => {
                if let Some(d) = &mut self.settings
                    && let Some(dir) = rfd::FileDialog::new().set_title("Pick the game's folder").pick_folder()
                {
                    d.project.game = paths::normalize(&dir).to_string_lossy().into();
                }
            }
            Action::WriteUp(id) => {
                self.store.ask_write_up(id)?;
                self.data.select(None);
                self.chat_open = true;
                self.runner.wake();
            }
            Action::OpenPhone => self.open_phone(),
            Action::ClosePhone => self.close_phone(),
            Action::PhoneLink(on) => self.phone_link(on)?,
            Action::ForgetPhone(id) => self.store.forget_phone(id)?,
            Action::DismissProblem => self.problem = None,
            Action::OpenHelp => self.setup.open = true,
            Action::CloseHelp => self.setup.open = false,
            Action::CheckAgain => self.setup.look(ctx),
            Action::Report => report::make(&self.store, self.setup.found.as_ref(), self.problem.as_deref())?,
            Action::Understood => self.understood()?,
            Action::NotYet => self.setup.first_start = None,
            Action::CancelClose => self.confirm_close = false,
            Action::Close => {
                self.closing = true;
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        }
        Ok(())
    }
}
