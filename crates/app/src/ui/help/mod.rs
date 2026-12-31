//! What is ready, how dibs works in five lines, and how to report a problem.

mod needs;

use egui::{Context, RichText, Ui};

use super::{theme, widgets};
use crate::app::{Action, Setup};

const STEPS: [&str; 5] = [
    "Add a project: any folder you want work done in.",
    "Tell the planner what you want, in the box along the bottom.",
    "Press Start workers. They take cards from Todo, and another Claude checks each one.",
    "Look under Needs you for finished work and questions.",
    "Had another idea? Ctrl+Enter saves it without disturbing anyone.",
];

pub fn show(ctx: &Context, setup: &Setup, actions: &mut Vec<Action>) {
    let modal = widgets::dialog("help").show(ctx, |ui| {
        ui.set_width(560.0);
        let blocked = setup.found.as_ref().is_some_and(|f| !f.can_work());
        ui.label(RichText::new(if blocked { "Almost ready" } else { "Help" }).font(theme::bold(20.0)));
        needs::show(ui, setup, actions);
        if !blocked {
            heading(ui, "How it works");
            for (i, step) in STEPS.iter().enumerate() {
                ui.label(format!("{}. {step}", i + 1));
            }
        }
        heading(ui, "Something wrong?");
        ui.label(widgets::faint("This makes a text file with versions and errors, and opens it. Nothing is sent: read it, then send it yourself. No cards or chats are in it, but an error can name a file."));
        ui.horizontal(|ui| {
            if ui.button("Make a problem report").clicked() {
                actions.push(Action::Report);
            }
            ui.label(widgets::faint(format!("dibs {}", env!("CARGO_PKG_VERSION"))));
        });
        ui.add_space(8.0);
        if widgets::primary(ui, "Close", theme::BLUE).clicked() {
            actions.push(Action::CloseHelp);
        }
    });
    if modal.should_close() {
        actions.push(Action::CloseHelp);
    }
}

fn heading(ui: &mut Ui, words: &str) {
    ui.add_space(10.0);
    ui.label(RichText::new(words).font(theme::bold(15.0)));
}
