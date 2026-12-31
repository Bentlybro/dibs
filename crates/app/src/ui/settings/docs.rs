//! The folder with guides that every Claude on the project is pointed to.

use std::path::Path;

use dibs_core::Project;
use egui::{Label, RichText, Ui};

use super::{question, theme, widgets};
use crate::app::Action;

pub fn show(ui: &mut Ui, p: &mut Project, actions: &mut Vec<Action>) {
    if !p.game.is_empty() {
        question(ui, "This Dreamport reads");
        ui.horizontal(|ui| {
            if ui.button("Change").clicked() {
                actions.push(Action::PickGame);
            }
            ui.add(Label::new(&p.game).truncate());
        });
    }
    question(ui, "Got docs they should follow?");
    ui.horizontal(|ui| {
        let text = if p.docs.is_empty() { "Pick a folder" } else { "Change" };
        if ui.button(text).clicked() {
            actions.push(Action::PickDocs);
        }
        if !p.docs.is_empty() {
            if ui.button("Clear").clicked() {
                p.docs.clear();
            }
            ui.add(Label::new(&p.docs).truncate());
        }
    });
    if !p.docs.is_empty() && !Path::new(&p.docs).is_dir() {
        ui.label(RichText::new("This folder can't be opened right now.").color(theme::AMBER));
        return;
    }
    ui.label(widgets::faint("The planner picks the guides that matter for each card. Workers and checkers read those."));
}
