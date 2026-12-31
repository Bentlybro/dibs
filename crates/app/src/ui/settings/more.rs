//! The second page: what most people never need.

use dibs_core::{
    Mode,
    claude::{EFFORTS, MODELS},
};
use egui::{TextEdit, Ui};

use super::{SettingsDraft, choice, question, widgets};

pub fn show(ui: &mut Ui, d: &mut SettingsDraft) {
    let p = &mut d.project;
    question(ui, "Which Claude?");
    pick(ui, MODELS, &mut p.model);
    question(ui, "How hard should it think?");
    pick(ui, EFFORTS, &mut p.effort);

    let q = question(ui, "Anything every worker should know?");
    let hint = "For example: always run the tests, never touch the art folder.";
    ui.add(TextEdit::multiline(&mut p.notes).hint_text(hint).desired_rows(3).desired_width(f32::INFINITY)).labelled_by(q.id);

    question(ui, "Save some of your Claude limit for yourself");
    ui.horizontal(|ui| {
        for (at, name) in [(50, "Half"), (75, "A quarter"), (90, "A little"), (100, "None")] {
            if choice::pill(ui, d.pause_at == at, name).clicked() {
                d.pause_at = at;
            }
        }
    });
    ui.label(widgets::faint(format!("Workers start no new cards past {}%. Counts for every project.", d.pause_at)));

    if p.mode == Mode::Worktree {
        let q = question(ui, "Finished work goes into this git branch");
        ui.add(TextEdit::singleline(&mut p.base_branch).desired_width(200.0)).labelled_by(q.id);
    }
}

/// One pill per option. A value that isn't on the list gets its own.
fn pick(ui: &mut Ui, options: &[(&str, &str)], value: &mut String) {
    ui.horizontal(|ui| {
        for (key, name) in options {
            if choice::pill(ui, value == key, name).clicked() {
                *value = key.to_string();
            }
        }
        if !options.iter().any(|(key, _)| value == key) {
            let _ = choice::pill(ui, true, value);
        }
    });
}
