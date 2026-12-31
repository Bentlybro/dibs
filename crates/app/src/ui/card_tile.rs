//! One card on the board.

use dibs_core::{Card, Phase, Status, time};
use egui::{Color32, CursorIcon, FontId, Frame, Label, Margin, RichText, Sense, Stroke, Ui, UiBuilder, WidgetInfo, text::{LayoutJob, TextFormat},};

use super::{drag, glide, theme, widgets};
use crate::app::{Action, BoardData};

pub fn show(ui: &mut Ui, data: &BoardData, c: &Card, actions: &mut Vec<Action>) {
    let movable = matches!(c.status, Status::Idea | Status::Todo);
    let sense = if movable { Sense::click_and_drag() } else { Sense::click() };
    let selected = data.selected_card().is_some_and(|s| s.id == c.id);
    let r = ui
        .scope_builder(UiBuilder::new().id_salt(("card", c.id)).sense(sense), |ui| {
            let hot = ui.response().hovered();
            if ui.response().dragged() {
                // The real one is in your hand.
                ui.set_opacity(0.3);
            }
            let marked = data.marked.contains(&c.id);
            let edge = if marked || selected { Stroke::new(1.0, theme::BLUE) } else { Stroke::new(1.0, edge(data, c)) };
            Frame::new()
                .fill(if marked { theme::PICKED } else if hot { theme::TILE_HOVER } else { theme::TILE })
                .stroke(edge)
                .corner_radius(10)
                .inner_margin(Margin::symmetric(13, 10))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 5.0;
                    ui.add(Label::new(title(c)).wrap().selectable(false));
                    if let Some(note) = data.notes.get(&c.id) {
                        ui.add(Label::new(widgets::faint(note)).wrap().selectable(false));
                    }
                    if data.live.contains(&c.id) {
                        let step = RichText::new(data.step(c.id)).small().color(doing(data, c).1);
                        ui.add(Label::new(step).truncate().selectable(false));
                    }
                    if c.status != Status::Idea || c.priority == 1 {
                        ui.horizontal_wrapped(|ui| {
                            ui.spacing_mut().item_spacing.x = 6.0;
                            footer(ui, data, c);
                        });
                    }
                });
        })
        .response;
    r.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, format!("Card {}: {}", c.id, c.title)));
    glide::track(ui, c, r.rect);
    if movable {
        let together = data.marked.contains(&c.id);
        drag::follow(ui, c, &r, if together { data.marked.len() } else { 1 });
    }
    if r.on_hover_cursor(CursorIcon::PointingHand).clicked() {
        let held = ui.input(|i| i.modifiers);
        if held.command || held.shift {
            // Only cards you can move or archive.
            if BoardData::can_mark(c) {
                actions.push(Action::Mark { card: c.id, range: held.shift });
            }
            return;
        }
        actions.push(Action::Select(if selected { None } else { Some(c.id) }));
    }
}

/// Ideas are many, so their number goes behind the title to save a line.
fn title(c: &Card) -> LayoutJob {
    let mut job = LayoutJob::simple(c.title.clone(), theme::bold(14.5), theme::TEXT, f32::INFINITY);
    if c.status == Status::Idea {
        job.append(&format!("#{}", c.id), 7.0, TextFormat::simple(FontId::proportional(12.5), theme::FAINT));
    }
    job
}

/// Only cards with something going on get a coloured edge.
fn edge(data: &BoardData, c: &Card) -> Color32 {
    match c.status {
        Status::Doing if data.live.contains(&c.id) => doing(data, c).1.gamma_multiply(0.45),
        Status::NeedsYou => theme::call_color(c).gamma_multiply(0.45),
        _ => theme::LINE.gamma_multiply(0.7),
    }
}

fn footer(ui: &mut Ui, data: &BoardData, c: &Card) {
    if c.status != Status::Idea {
        ui.add(Label::new(widgets::faint(format!("#{}", c.id))).selectable(false));
    }
    match c.status {
        Status::Doing => {
            let (text, color) = doing(data, c);
            let live = data.live.contains(&c.id);
            if live {
                widgets::pulse(ui, color);
            }
            widgets::tag(ui, text, color);
            if live {
                ui.add(Label::new(widgets::faint(time::since(c.updated))).selectable(false));
            }
        }
        Status::NeedsYou => {
            if !c.merge_problem.is_empty() {
                widgets::tag(ui, "Can't merge", theme::RED);
            } else if !c.call().is_empty() {
                widgets::tag(ui, c.call(), theme::call_color(c));
            }
        }
        Status::Done => {
            ui.add(Label::new(widgets::faint(time::ago(c.updated))).selectable(false));
        }
        _ => {
            if c.priority == 1 {
                widgets::tag(ui, "First", theme::AMBER);
            }
            if c.try_out {
                widgets::tag(ui, "For you to try", theme::BLUE);
            }
            let waits = data.blockers(c);
            if c.status == Status::Todo && !waits.is_empty() {
                let ids: Vec<_> = waits.iter().map(|d| format!("#{d}")).collect();
                let words = format!("after {}", ids.join(", "));
                // Workers never take ideas, so this one would wait forever.
                let stuck = waits.iter().any(|d| data.cards.iter().any(|x| x.id == *d && x.status == Status::Idea));
                if stuck {
                    let text = RichText::new(format!("{words}, still an idea")).small().color(theme::AMBER);
                    ui.add(Label::new(text).wrap().selectable(false)).on_hover_text("Workers only take cards from Todo. Move that one there too.");
                } else {
                    ui.add(Label::new(widgets::faint(words)).selectable(false));
                }
            }
        }
    }
    if matches!(c.status, Status::NeedsYou | Status::Done) && c.lines_added + c.lines_removed > 0 {
        ui.add(Label::new(RichText::new(format!("+{}", c.lines_added)).small().color(theme::GREEN)).selectable(false));
        ui.add(Label::new(RichText::new(format!("-{}", c.lines_removed)).small().color(theme::RED)).selectable(false));
    }
}

/// What a card in Doing is up to, in a word or two.
pub fn doing(data: &BoardData, c: &Card) -> (&'static str, Color32) {
    if c.held {
        return ("In your session", theme::VIOLET);
    }
    match (data.live.contains(&c.id), c.phase) {
        (true, _) if !data.is_running(c.project_id) => ("Finishing", theme::AMBER),
        (true, Phase::Work) => ("Working", theme::BLUE),
        (true, Phase::Check) => ("Checking", theme::GREEN),
        (false, _) if !data.is_running(c.project_id) => ("Paused", theme::FAINT),
        (false, _) => ("Next in line", theme::FAINT),
    }
}
