//! App state and the frame loop. Drawing is in `ui`; what buttons do is in
//! `actions`.

mod actions;
mod away;
mod board_data;
mod dreamport;
mod machines;
mod older;
mod phone;
mod pictures;
mod report;
mod setup;
mod terminal;

use std::time::Duration;

use dibs_core::{
    Store,
    sessions::UsedFolder,
};
use dibs_remote::Remote;
use dibs_runner::Runner;
use egui::{Context, UserAttentionType, ViewportCommand};

pub use self::{actions::Action, away::Summary, board_data::BoardData, machines::{Connect, Machine}, pictures::Target, setup::Setup};
use crate::ui::{self, composer::Place, detail::DetailState, draft::Draft, dreamport::DreamportDraft, sessions::Sessions, settings::SettingsDraft};

const REFRESH: Duration = Duration::from_millis(400);

pub struct App {
    store: Store,
    data: BoardData,
    /// dibs on your other PCs.
    far: Vec<Machine>,
    /// The one on screen. `None` is this PC.
    at: Option<usize>,
    /// While you connect to another one.
    connect: Option<Connect>,
    away: away::Away,
    draft: Draft,
    chat_open: bool,
    sessions: Option<Sessions>,
    /// Older chats being read for a planner.
    reading: Option<older::Reading>,
    /// Folders to pick from, while adding a project.
    folders: Option<Vec<UsedFolder>>,
    /// While you set one up.
    dreamport: Option<DreamportDraft>,
    detail: DetailState,
    settings: Option<SettingsDraft>,
    /// The last thing that went wrong, shown until dismissed.
    problem: Option<String>,
    /// Whether Claude Code and git are ready, and the Help window.
    setup: Setup,
    confirm_close: bool,
    closing: bool,
    /// The code on screen, while the phone dialog is open.
    phone: Option<String>,
    remote: Option<Remote>,
    /// Last, so workers stop only after everything else is gone.
    runner: Runner,
}

impl App {
    pub fn new(ctx: &Context, store: Store, runner: Runner) -> Self {
        ui::fonts::install(ctx);
        ui::theme::apply(ctx);
        egui_extras::install_image_loaders(ctx);
        let (remote, problem) = match phone::at_start(&store, &runner.handle()) {
            Ok(remote) => (remote, None),
            Err(e) => (None, Some(format!("Your phone can't connect. {e:#}"))),
        };
        Self {
            data: BoardData::new(&store),
            far: machines::saved(&store, ctx),
            at: None,
            connect: None,
            away: away::Away::new(&store),
            store,
            draft: Draft::default(),
            chat_open: true,
            sessions: None,
            reading: None,
            folders: None,
            dreamport: None,
            detail: DetailState::default(),
            settings: None,
            problem,
            setup: Setup::new(ctx),
            confirm_close: false,
            closing: false,
            phone: None,
            remote,
            runner,
        }
    }

    fn refresh(&mut self, ctx: &Context) {
        self.data.live = self.runner.live();
        self.data.planners = self.runner.planners().into_iter().collect();
        match self.data.refresh(&self.store) {
            Ok(news) => {
                if news.needs_you && !ctx.input(|i| i.focused) {
                    ctx.send_viewport_cmd(ViewportCommand::RequestUserAttention(UserAttentionType::Informational));
                }
                if news.fresh {
                    self.offer_sessions();
                }
                if news.show {
                    ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
                    ctx.send_viewport_cmd(ViewportCommand::Focus);
                }
            }
            Err(e) => self.problem = Some(format!("Could not read the board: {e:#}")),
        }
    }

    /// The board on screen: this PC's, or another one's.
    fn shown(&self) -> &BoardData {
        self.at.and_then(|i| self.far.get(i)).map_or(&self.data, |m| &m.data)
    }

    /// A folder you just opened: let you pick which Claude session to carry on.
    fn offer_sessions(&mut self) {
        self.sessions = self.data.project().map(Sessions::new).filter(Sessions::worth_showing);
    }

    /// One project: its board, the open card, the chat and the box.
    fn board(&mut self, ui: &mut egui::Ui, actions: &mut Vec<Action>) {
        // Spelled out, so the drafts can change meanwhile.
        let data = self.at.and_then(|i| self.far.get(i)).map_or(&self.data, |m| &m.data);
        if data.project().is_some() {
            ui::composer::show(ui, &mut self.draft, Place::Board { data, chat_open: self.chat_open }, actions);
        }
        // One thing beside the board at a time: the open card, or the chat.
        if let Some(card) = data.selected_card() {
            ui::detail::show(ui, data, card, &mut self.detail, actions);
            if self.detail.wide {
                return;
            }
        } else if self.chat_open && data.project().is_some() {
            ui::chat::show(ui, data, actions);
        }
        ui::board::show(ui, data, actions);
    }

    /// Closing with workers running asks first.
    fn guard_close(&mut self, ctx: &Context) {
        if ctx.input(|i| i.viewport().close_requested()) && !self.closing && !self.data.live.is_empty() {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.confirm_close = true;
        }
    }
}

impl eframe::App for App {
    fn raw_input_hook(&mut self, ctx: &Context, raw: &mut egui::RawInput) {
        ui::window::resize(ctx, raw);
    }

    fn logic(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        self.refresh(ctx);
        self.refresh_far(ctx);
        self.setup.refresh();
        if ctx.input(|i| !i.events.is_empty())
            && let Err(e) = self.away.back(&self.store, self.data.all.values().flatten(), self.data.questions.values().flatten())
        {
            self.problem = Some(format!("{e:#}"));
        }
        self.guard_close(ctx);
        ctx.request_repaint_after(REFRESH);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _: &mut eframe::Frame) {
        let mut actions = Vec::new();
        if !self.shown().marked.is_empty() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
            actions.push(Action::ClearMarks);
        }
        if ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::B)) {
            actions.push(Action::ToggleSidebar);
        }
        if !self.data.sidebar_hidden() {
            ui::sidebar::show(ui, &self.data, &self.far, self.at, &mut actions);
        }
        let calls = self.data.calls() + self.far.iter().map(|m| m.data.calls()).sum::<usize>();
        let far = self.at.and_then(|i| self.far.get(i));
        ui::topbar::show(ui, self.shown(), far, self.data.sidebar_hidden(), calls, &mut actions);
        if let Some(text) = &self.problem {
            ui::problem::show(ui, text, &mut actions);
        }
        if let Some(s) = &self.away.news {
            ui::away::show(ui, s, &mut actions);
        }
        let data = self.at.and_then(|i| self.far.get(i)).map_or(&self.data, |m| &m.data);
        if let Some(m) = far.filter(|m| m.data.projects.is_empty()) {
            ui::far::nothing(ui, m);
        } else if data.overview && !data.projects.is_empty() {
            ui::composer::show(ui, &mut self.draft, Place::All(data), &mut actions);
            ui::overview::show(ui, data, &mut actions);
        } else {
            self.board(ui, &mut actions);
        }
        if let Some(draft) = &mut self.settings {
            ui::settings::show(ui.ctx(), draft, &mut actions);
        }
        if let Some(s) = &mut self.sessions {
            ui::sessions::show(ui.ctx(), s, &mut actions);
        }
        if let Some(folders) = &self.folders {
            ui::add::show(ui.ctx(), folders, &self.data.projects, &mut actions);
        }
        if let Some(draft) = &mut self.dreamport {
            ui::dreamport::show(ui.ctx(), draft, &mut actions);
        }
        if let Some(code) = &self.phone {
            ui::phone::show(ui.ctx(), self.link(code), &self.data.phones, &mut actions);
        }
        if let Some(c) = &mut self.connect {
            ui::connect::show(ui.ctx(), c, &self.far, &mut actions);
        }
        if let Some(r) = &self.reading {
            ui::older::reading(ui.ctx(), r.count, &mut actions);
        }
        if self.setup.open {
            ui::help::show(ui.ctx(), &self.setup, &mut actions);
        }
        if self.setup.first_start.is_some() {
            ui::first_start::show(ui.ctx(), &mut actions);
        }
        if self.confirm_close {
            ui::close::show(ui.ctx(), self.data.live.len(), &mut actions);
        }
        ui::window::show(ui.ctx());
        if let Err(e) = self.catch_pictures(ui.ctx()) {
            self.problem = Some(format!("{e:#}"));
        }
        if let Err(e) = self.chats_read() {
            self.problem = Some(format!("{e:#}"));
        }
        for a in actions {
            if let Err(e) = self.apply(ui.ctx(), a) {
                self.problem = Some(format!("{e:#}"));
            }
        }
    }
}
