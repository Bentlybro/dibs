//! Something for you to try: what to do, what to look at, and how it went.

use dibs_core::Card;
use egui::{Frame, Margin, RichText, ScrollArea, Stroke, TextEdit, Ui};

use super::{DetailState, draft, markdown, theme, widgets};
use crate::app::Action;

pub fn show(ui: &mut Ui, c: &Card, state: &mut DetailState, actions: &mut Vec<Action>) {
    let color = theme::call_color(c);
    Frame::new().fill(color.gamma_multiply(0.1)).stroke(Stroke::new(1.0, color.gamma_multiply(0.35))).corner_radius(12).inner_margin(Margin::same(14)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(c.call()).font(theme::bold(15.0)).color(color));
        ui.label(widgets::faint("Whenever you like. The workers carry on without it."));
        let room = (ui.available_height() * 0.45).max(160.0);
        ScrollArea::vertical().id_salt("try").max_height(room).auto_shrink([false, true]).show(ui, |ui| {
            markdown::show(ui, &c.body);
            if !c.done_when.is_empty() {
                ui.label(RichText::new("What to look at").font(theme::bold(13.5)).color(theme::FAINT));
                markdown::show(ui, &c.done_when);
            }
        });
        draft::removable(ui, &mut state.reply.images);
        let edit = TextEdit::multiline(&mut state.reply.text).hint_text("Something wrong? Say what you saw.").desired_rows(2).desired_width(f32::INFINITY);
        ScrollArea::vertical().id_salt("reply").max_height(180.0).show(ui, |ui| state.typing = ui.add(edit).has_focus());
        ui.horizontal(|ui| {
            // With a problem still in the box, one wrong click would lose it.
            let works = ui.add_enabled_ui(state.reply.is_empty(), |ui| widgets::primary(ui, "It works", theme::GREEN)).inner;
            if works.on_disabled_hover_text("Report what you wrote first.").clicked() {
                actions.push(Action::Accept(c.id));
            }
            let tip = "The planner turns it into cards. This card stays, so you can go on trying.";
            if ui.add_enabled(!state.reply.is_empty(), egui::Button::new("Report it")).on_hover_text(tip).clicked() {
                actions.push(Action::Reply(c.id));
            }
        });
    });
}
