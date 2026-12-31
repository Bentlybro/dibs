//! Bring an earlier chat to the board: carry on a Claude session, or let the
//! planner read one from Codex.

use std::path::Path;

use dibs_core::{
    Project, chats,
    sessions::{self, SavedSession},
    time,
};
use egui::{Align, Context, Frame, Label, Layout, Margin, RichText, ScrollArea, Ui};

use super::{
    choice,
    icons::{self, Icon},
    older::{self, Older},
    theme, widgets,
};
use crate::app::Action;

/// The window with your earlier chats.
pub struct Sessions {
    claude: Vec<SavedSession>,
    pub older: Older,
    /// The second page, with chats the planner can only read.
    reading: bool,
}

impl Sessions {
    pub fn new(p: &Project) -> Self {
        let claude = sessions::saved(Path::new(&p.path));
        let game = Path::new(&p.game).file_name().unwrap_or_default().to_string_lossy();
        let docs = Some(Path::new(&p.docs)).filter(|d| !d.as_os_str().is_empty());
        let older = Older::new(chats::older(Path::new(&p.path), &game, docs));
        Self { reading: claude.is_empty() && older.near() > 0, claude, older }
    }

    /// Whether to offer it by itself when you open a folder.
    pub fn worth_showing(&self) -> bool {
        !self.claude.is_empty() || self.older.near() > 0
    }
}

pub fn show(ctx: &Context, s: &mut Sessions, actions: &mut Vec<Action>) {
    let modal = widgets::dialog("sessions").show(ctx, |ui| {
        ui.set_width(720.0);
        ui.label(RichText::new("Earlier chats").font(theme::bold(20.0)));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            for (page, name) in [(false, "Claude in this folder"), (true, "Codex and others")] {
                if choice::pill(ui, s.reading == page, name).clicked() {
                    s.reading = page;
                }
            }
        });
        ui.add_space(6.0);
        if s.reading {
            others(ui, &mut s.older, actions);
        } else {
            claude(ui, &s.claude, actions);
        }
    });
    if modal.should_close() {
        actions.push(Action::CloseSessions);
    }
}

fn others(ui: &mut Ui, older: &mut Older, actions: &mut Vec<Action>) {
    ui.label(widgets::faint(
        "Tick the ones about this project. The planner reads what was said and tells you where things were left.\n\
         The planner chat you have here stays, and so do the old chats.",
    ));
    older::show(ui, older, 380.0);
    ui.horizontal(|ui| {
        if icons::labeled(ui, Icon::Send, "Give to the planner", Some(theme::BLUE), !older.picked.is_empty()).clicked() {
            actions.push(Action::GiveChats);
        }
        if ui.button("Close").clicked() {
            actions.push(Action::CloseSessions);
        }
    });
}

fn claude(ui: &mut Ui, list: &[SavedSession], actions: &mut Vec<Action>) {
    ui.label(widgets::faint(
        "Pick one to carry on, or close this to start fresh.\n\
         Terminal: resumes the session itself, with the board added. It can file cards and do them.\n\
         Here: carries on in the chat below as the planner. It works on a copy, so the original stays as it was.",
    ));
    if list.is_empty() {
        ui.label("There are none yet.");
    }
    ScrollArea::vertical().max_height(420.0).auto_shrink([false, true]).show(ui, |ui| {
        for s in list {
            row(ui, s, actions);
        }
    });
    ui.horizontal(|ui| {
        if icons::labeled(ui, Icon::Chat, "New planner in a terminal", None, true).clicked() {
            actions.push(Action::PlannerInTerminal);
        }
        if ui.button("Close").clicked() {
            actions.push(Action::CloseSessions);
        }
    });
}

fn row(ui: &mut Ui, s: &SavedSession, actions: &mut Vec<Action>) {
    Frame::new().fill(theme::TILE).corner_radius(10).inner_margin(Margin::symmetric(12, 8)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("Here").on_hover_text("Clears the chat below and carries on this session there.").clicked() {
                    actions.push(Action::ContinueHere(s.id.clone()));
                }
                if ui.button("Terminal").on_hover_text("Close it anywhere else first.").clicked() {
                    actions.push(Action::ContinueInTerminal(s.id.clone()));
                }
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.add(Label::new(RichText::new(&s.title).font(theme::bold(14.5))).truncate());
                    ui.label(widgets::faint(time::ago(s.last_used)));
                });
            });
        });
    });
}
