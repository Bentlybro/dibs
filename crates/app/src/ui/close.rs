use egui::{Context, RichText};

use super::{theme, widgets};
use crate::app::Action;

pub fn show(ctx: &Context, live: usize, actions: &mut Vec<Action>) {
    let modal = widgets::dialog("close").show(ctx, |ui| {
        ui.set_width(380.0);
        ui.label(RichText::new("Close dibs?").font(theme::bold(20.0)));
        let who = if live == 1 { "1 worker is".to_string() } else { format!("{live} workers are") };
        ui.label(format!("{who} still going. Closing pauses the work, and it carries on next time you open dibs."));
        ui.horizontal(|ui| {
            if widgets::primary(ui, "Pause and close", theme::AMBER).clicked() {
                actions.push(Action::Close);
            }
            if ui.button("Keep it open").clicked() {
                actions.push(Action::CancelClose);
            }
        });
    });
    if modal.should_close() {
        actions.push(Action::CancelClose);
    }
}
