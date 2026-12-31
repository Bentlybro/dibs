//! One short box when you come back: what got done, and whether you're needed.

use egui::{Align, Frame, Label, Layout, Margin, RichText, Stroke, Ui};

use super::{theme, widgets};
use crate::app::{Action, Summary};

pub fn show(ui: &mut Ui, s: &Summary, actions: &mut Vec<Action>) {
    let outside = Frame::new().fill(theme::BG).inner_margin(Margin { left: 16, right: 16, top: 0, bottom: 10 });
    egui::Panel::top("away").show_separator_line(false).frame(outside).show(ui, |ui| {
        let edge = if s.needs_you() { theme::AMBER } else { theme::GREEN };
        let frame = Frame::new().fill(theme::COLUMN).stroke(Stroke::new(1.0, edge.gamma_multiply(0.45))).corner_radius(12).inner_margin(Margin::symmetric(16, 10));
        frame.show(ui, |ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.button("Got it").clicked() {
                    actions.push(Action::SeenAway);
                }
                if s.needs_you() && widgets::primary(ui, "Show me", theme::AMBER).clicked() {
                    actions.push(Action::ShowAll);
                    actions.push(Action::SeenAway);
                }
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.y = 2.0;
                    ui.add(Label::new(widgets::faint(format!("While you were away, {}", s.gone))).truncate());
                    ui.add(Label::new(RichText::new(s.words()).font(theme::bold(16.0))).truncate());
                    if !s.done.is_empty() {
                        let titles: Vec<_> = s.done.iter().map(|(id, title)| format!("#{id} {title}")).collect();
                        ui.add(Label::new(widgets::faint(titles.join(", "))).truncate());
                    }
                });
            });
        });
    });
}
