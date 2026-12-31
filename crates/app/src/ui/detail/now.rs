//! What is happening on a card in Doing, this moment.

use dibs_core::{Card, time};
use egui::{Align, Frame, Label, Layout, Margin, RichText, Ui, vec2};

use super::{theme, widgets};
use crate::{
    app::{Action, BoardData},
    ui::card_tile,
};

pub fn show(ui: &mut Ui, data: &BoardData, c: &Card, actions: &mut Vec<Action>) {
    let (state, color) = card_tile::doing(data, c);
    let live = data.live.contains(&c.id);
    Frame::new().fill(theme::TILE).corner_radius(12).inner_margin(Margin::symmetric(14, 10)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        // A set height keeps the words level with the button.
        ui.allocate_ui_with_layout(vec2(ui.available_width(), 32.0), Layout::left_to_right(Align::Center), |ui| {
            if live {
                widgets::pulse(ui, color);
            }
            ui.label(RichText::new(state).font(theme::bold(15.0)).color(color));
            if live {
                ui.label(widgets::faint(time::since(c.updated)));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| buttons(ui, c, actions));
        });
        if live {
            ui.add(Label::new(data.step(c.id)).truncate());
            if !data.is_running(c.project_id) {
                ui.add(Label::new(widgets::faint("Workers are paused. This one finishes its part, then waits.")).wrap());
            }
        } else if !c.held && !data.is_running(c.project_id) {
            ui.add(Label::new(widgets::faint("Carries on when you press Start workers.")).wrap());
        }
    });
}

fn buttons(ui: &mut Ui, c: &Card, actions: &mut Vec<Action>) {
    if c.held {
        let tip = "For when that session is gone. A worker does the card instead.";
        if ui.button("Put back in Todo").on_hover_text(tip).clicked() {
            actions.push(Action::GiveBack(c.id));
        }
        return;
    }
    let tip = "Ends it now. What it changed so far stays, and you can carry on later.";
    if ui.button("Stop").on_hover_text(tip).clicked() {
        actions.push(Action::Stop(c.id));
    }
}
