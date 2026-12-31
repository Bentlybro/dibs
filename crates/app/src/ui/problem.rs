use egui::{Frame, Margin, RichText, Ui};

use super::theme;
use crate::app::Action;

/// A strip under the top bar with the last thing that went wrong.
pub fn show(ui: &mut Ui, text: &str, actions: &mut Vec<Action>) {
    egui::Panel::top("problem")
        .frame(Frame::new().fill(theme::RED.gamma_multiply(0.2)).inner_margin(Margin::symmetric(14, 8)))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(text).color(theme::RED));
                if ui.button("Dismiss").clicked() {
                    actions.push(Action::DismissProblem);
                }
                if ui.button("Report it").clicked() {
                    actions.push(Action::Report);
                }
            });
        });
}
