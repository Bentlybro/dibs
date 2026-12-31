//! One card: beside the board, or filling the window.

mod changes;
mod log;
mod now;
mod respond;
mod story;
mod task;
mod try_out;

use dibs_core::{Card, Status};
use egui::{Align, CornerRadius, Frame, Label, Layout, Margin, RichText, Ui, vec2};

use super::{
    draft::{self, Draft},
    icons::{self, Icon},
    markdown, theme, widgets,
};
use crate::app::{Action, BoardData};

/// Lines longer than this are hard to read.
const READABLE: f32 = 980.0;

#[derive(Clone, Copy, PartialEq)]
enum Tab {
    Progress,
    Task,
    Log,
    Changes,
}

#[derive(Default)]
pub struct DetailState {
    pub reply: Draft,
    /// You are in the reply box, so pasted pictures go there.
    pub typing: bool,
    /// Filling the window instead of beside the board.
    pub wide: bool,
    /// What you picked. Until then it follows the card.
    tab: Option<Tab>,
    /// Show the whole log, not just the latest part.
    all: bool,
}

impl DetailState {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    fn tab(&self, card: &Card) -> Tab {
        let fresh = matches!(card.status, Status::Idea | Status::Todo);
        match self.tab {
            Some(Tab::Changes) if card.head_commit.is_none() => Tab::Progress,
            Some(tab) => tab,
            None if fresh => Tab::Task,
            None => Tab::Progress,
        }
    }
}

pub fn show(ui: &mut Ui, data: &BoardData, card: &Card, state: &mut DetailState, actions: &mut Vec<Action>) {
    state.typing = false;
    let frame = Frame::new().fill(theme::COLUMN).inner_margin(Margin::same(18));
    if state.wide {
        let frame = frame.corner_radius(CornerRadius { nw: 14, sw: 14, ne: 0, se: 0 });
        egui::CentralPanel::default().frame(frame).show(ui, |ui| contents(ui, data, card, state, actions));
        return;
    }
    egui::Panel::right("side")
        .default_size(theme::SIDE)
        .size_range(340.0..=900.0)
        .show_separator_line(false)
        .frame(frame.corner_radius(CornerRadius { nw: 14, sw: 14, ne: 0, se: 0 }))
        .show(ui, |ui| contents(ui, data, card, state, actions));
}

fn contents(ui: &mut Ui, data: &BoardData, card: &Card, state: &mut DetailState, actions: &mut Vec<Action>) {
    header(ui, data, card, state, actions);
    respond::show(ui, data, card, state, actions);
    ui.add_space(4.0);
    tabs(ui, card, state);
    ui.add_space(4.0);
    let tab = state.tab(card);
    let width = if tab == Tab::Changes { f32::INFINITY } else { READABLE };
    let size = vec2(ui.available_width().min(width), ui.available_height());
    ui.allocate_ui(size, |ui| match tab {
        Tab::Progress => {
            // While it needs you, the result is already in the box above.
            story::show(ui, card.id, &data.events, card.status != Status::NeedsYou)
        },
        Tab::Task => task::show(ui, card, actions),
        Tab::Log => log::show(ui, card.id, &data.events, &mut state.all),
        Tab::Changes => match &data.diff {
            Some(lines) => changes::show(ui, lines),
            None => {
                ui.label(widgets::faint("Loading"));
                actions.push(Action::LoadDiff);
            }
        },
    });
}

fn header(ui: &mut Ui, data: &BoardData, card: &Card, state: &mut DetailState, actions: &mut Vec<Action>) {
    ui.with_layout(Layout::right_to_left(Align::Min), |ui| {
        ui.spacing_mut().item_spacing.x = 2.0;
        if icons::button(ui, Icon::Close, "Close").clicked() {
            actions.push(Action::Select(None));
        }
        let (icon, tip) = if state.wide { (Icon::Shrink, "Back beside the board") } else { (Icon::Grow, "Fill the window") };
        if icons::button(ui, icon, tip).clicked() {
            state.wide = !state.wide;
        }
        ui.with_layout(Layout::top_down(Align::Min), |ui| {
            ui.spacing_mut().item_spacing.y = 3.0;
            ui.add(Label::new(RichText::new(&card.title).font(theme::bold(19.0))).wrap());
            let mut line = vec![format!("#{}", card.id)];
            line.extend(card.branch.clone());
            let waits = data.blockers(card);
            if !waits.is_empty() {
                line.push(format!("waits for {}", waits.iter().map(|d| format!("#{d}")).collect::<Vec<_>>().join(", ")));
            }
            ui.add(Label::new(widgets::faint(line.join("   "))).wrap());
        });
    });
}

fn tabs(ui: &mut Ui, card: &Card, state: &mut DetailState) {
    let mut tab = state.tab(card);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 4.0;
        for (t, name) in [(Tab::Progress, "Progress"), (Tab::Task, "Task"), (Tab::Log, "Log"), (Tab::Changes, "Changes")] {
            if (t != Tab::Changes || card.head_commit.is_some()) && ui.selectable_value(&mut tab, t, name).clicked() {
                state.tab = Some(t);
            }
        }
    });
}
