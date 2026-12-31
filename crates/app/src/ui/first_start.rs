//! Said once, before anyone's first worker: what it does and what it costs.

use egui::{Context, RichText};

use super::{theme, widgets};
use crate::app::Action;

const FACTS: [(&str, &str); 4] = [
    ("They work by themselves", "Workers change files and run commands on this PC, as you, without asking each time."),
    ("They are not locked in", "They are told to stay in the project and never to push. That is an instruction, not a wall."),
    ("Several at once use more", "Each one uses your Claude limit. Fewer workers makes it last longer: see Settings."),
    ("Pick a project you trust, with a backup", "Workers use the tools and notes it comes with. Have it in git, or keep a copy."),
];

pub fn show(ctx: &Context, actions: &mut Vec<Action>) {
    let modal = widgets::dialog("first-start").show(ctx, |ui| {
        ui.set_width(480.0);
        ui.label(RichText::new("Before your first workers start").font(theme::bold(20.0)));
        for (what, more) in FACTS {
            ui.add_space(4.0);
            ui.label(RichText::new(what).font(theme::bold(15.0)));
            ui.label(widgets::faint(more));
        }
        ui.add_space(10.0);
        ui.horizontal(|ui| {
            if widgets::primary(ui, "Got it, start workers", theme::GREEN).clicked() {
                actions.push(Action::Understood);
            }
            if ui.button("Not yet").clicked() {
                actions.push(Action::NotYet);
            }
        });
    });
    if modal.should_close() {
        actions.push(Action::NotYet);
    }
}
