//! Every project at once: what needs you, and what is being worked on.

use dibs_core::{Card, Project, Status};
use egui::{Align, Frame, Layout, Margin, RichText, ScrollArea, Stroke, Ui};

use super::{
    card_tile,
    icons::{self, Icon},
    question, theme, widgets,
};
use crate::app::{Action, BoardData};

/// Projects get at least this much width; a wide window fits more side by side.
const WIDTH: f32 = 400.0;
/// Waiting cards shown per project.
const NEXT: usize = 3;

pub fn show(ui: &mut Ui, data: &BoardData, actions: &mut Vec<Action>) {
    let margin = Margin { left: 16, right: 16, top: 2, bottom: 14 };
    egui::CentralPanel::default().frame(Frame::new().fill(theme::BG).inner_margin(margin)).show(ui, |ui| {
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            let projects = sorted(data);
            let n = ((ui.available_width() / WIDTH) as usize).clamp(1, projects.len().max(1));
            ui.columns(n, |columns| {
                for (i, p) in projects.iter().enumerate() {
                    project(&mut columns[i % n], data, p, actions);
                }
            });
        });
    });
}

fn cards<'a>(data: &'a BoardData, p: &Project, s: Status) -> Vec<&'a Card> {
    data.all.get(&p.id).into_iter().flatten().filter(|c| c.status == s).collect()
}

/// Whoever needs you comes first, then whoever is busy.
fn sorted(data: &BoardData) -> Vec<&Project> {
    let mut v: Vec<_> = data.projects.iter().collect();
    v.sort_by_key(|p| (data.needs_you(p.id) == 0, cards(data, p, Status::Doing).is_empty()));
    v
}

fn project(ui: &mut Ui, data: &BoardData, p: &Project, actions: &mut Vec<Action>) {
    let calls = cards(data, p, Status::NeedsYou);
    let doing = cards(data, p, Status::Doing);
    let edge = if data.needs_you(p.id) == 0 { theme::COLUMN } else { theme::AMBER.gamma_multiply(0.7) };
    let frame = Frame::new().fill(theme::COLUMN).stroke(Stroke::new(1.5, edge)).corner_radius(14).inner_margin(Margin::same(14));
    ui.push_id(p.id, |ui| {
        frame.show(ui, |ui| {
            ui.set_width(ui.available_width());
            header(ui, p, actions);
            if data.needs_you(p.id) > 0 {
                heading(ui, "Needs you", theme::AMBER);
            }
            for q in data.asked(p.id) {
                question::show(ui, q, actions);
            }
            tiles(ui, data, p, &calls, actions);
            section(ui, data, p, "Doing", theme::BLUE, &doing, actions);
            let todo = cards(data, p, Status::Todo);
            section(ui, data, p, "Up next", theme::FAINT, &todo[..todo.len().min(NEXT)], actions);
            let ideas = data.count(p.id, Status::Idea);
            let word = if ideas == 1 { "idea" } else { "ideas" };
            let rest = format!("{} to do, {ideas} {word}, {} done", todo.len(), data.count(p.id, Status::Done));
            ui.add_space(4.0);
            ui.label(widgets::faint(rest));
        });
    });
    ui.add_space(6.0);
}

fn header(ui: &mut Ui, p: &Project, actions: &mut Vec<Action>) {
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let (icon, text) = if p.running { (Icon::Pause, "Pause") } else { (Icon::Play, "Start") };
            if icons::labeled(ui, icon, text, (!p.running).then_some(theme::GREEN), true).clicked() {
                actions.push(Action::SetRunning(p.id, !p.running));
            }
            if ui.button("Open").clicked() {
                actions.push(Action::OpenProject(p.id));
            }
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(egui::Label::new(RichText::new(&p.name).font(theme::bold(18.0))).truncate()).on_hover_text(&p.path);
            });
        });
    });
}

fn section(
    ui: &mut Ui,
    data: &BoardData,
    p: &Project,
    name: &str,
    color: egui::Color32,
    list: &[&Card],
    actions: &mut Vec<Action>,
) {
    if list.is_empty() {
        return;
    }
    heading(ui, name, color);
    tiles(ui, data, p, list, actions);
}

fn heading(ui: &mut Ui, name: &str, color: egui::Color32) {
    ui.add_space(4.0);
    ui.label(RichText::new(name).font(theme::bold(13.5)).color(color));
}

fn tiles(ui: &mut Ui, data: &BoardData, p: &Project, list: &[&Card], actions: &mut Vec<Action>) {
    for c in list {
        // A click on a card here opens it on its own board.
        let mut pressed = Vec::new();
        card_tile::show(ui, data, c, &mut pressed);
        if !pressed.is_empty() {
            actions.push(Action::OpenCard(p.id, c.id));
        }
    }
}
