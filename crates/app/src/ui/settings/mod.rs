//! A few plain questions, and a second page for the rest. Whatever you pick is kept when you close it.

mod docs;
mod more;

use dibs_core::{Mode, Project};
use egui::{Align, Context, Layout, Response, RichText, Ui, vec2};

use super::{choice, theme, widgets};
use crate::app::Action;

const WIDTH: f32 = 560.0;
const HEIGHT: f32 = 490.0;
const GAP: f32 = 10.0;

pub struct SettingsDraft {
    pub project: Project,
    pub pause_at: i64,
    /// The folder is a git repo, so cards can have their own copies.
    pub can_copy: bool,
    /// On the second page.
    pub more: bool,
}

pub fn show(ctx: &Context, d: &mut SettingsDraft, actions: &mut Vec<Action>) {
    let modal = widgets::dialog("settings").show(ctx, |ui| {
        ui.set_width(WIDTH);
        ui.label(RichText::new(&d.project.name).font(theme::bold(20.0))).on_hover_text(&d.project.path);
        // Both pages are the same size, so the buttons never move under the mouse.
        ui.allocate_ui(vec2(WIDTH, HEIGHT), |ui| {
            ui.set_min_height(HEIGHT);
            if d.more {
                return more::show(ui, d);
            }
            accepting(ui, &mut d.project);
            kind(ui, d);
            if d.project.mode == Mode::Worktree {
                how_many(ui, &mut d.project);
            }
            docs::show(ui, &mut d.project, actions);
        });
        ui.horizontal(|ui| {
            if widgets::primary(ui, "Done", theme::BLUE).clicked() {
                actions.push(Action::CloseSettings);
            }
            if ui.button(if d.more { "Back" } else { "More options" }).clicked() {
                d.more = !d.more;
            }
            if d.more {
                let tip = "Takes it off the list. Your files and its cards stay, and come back if you add it again.";
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.button("Remove this project").on_hover_text(tip).clicked() {
                        actions.push(Action::RemoveProject(d.project.id));
                    }
                });
            }
        });
    });
    if modal.should_close() {
        actions.push(Action::CloseSettings);
    }
}

pub(super) fn question(ui: &mut Ui, text: &str) -> Response {
    ui.add_space(12.0);
    ui.label(RichText::new(text).font(theme::bold(15.0)))
}

fn pair(ui: &mut Ui, add: impl FnOnce(&mut Ui, f32)) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = GAP;
        add(ui, (WIDTH - GAP) / 2.0);
    });
}

fn accepting(ui: &mut Ui, p: &mut Project) {
    question(ui, "When a card is finished");
    pair(ui, |ui, w| {
        if choice::tile(ui, w, !p.auto_accept, "Ask me", "You look, then press Accept.").clicked() {
            p.auto_accept = false;
        }
        if choice::tile(ui, w, p.auto_accept, "Just keep going", "Checked work goes straight in.").clicked() {
            p.auto_accept = true;
        }
    });
}

fn kind(ui: &mut Ui, d: &mut SettingsDraft) {
    question(ui, "What is this project?");
    let mode = &mut d.project.mode;
    pair(ui, |ui, w| {
        ui.add_enabled_ui(d.can_copy, |ui| {
            let what = if d.can_copy { "Several cards at the same time." } else { "Needs a git repo with a commit." };
            if choice::tile(ui, w, *mode == Mode::Worktree, "Code", what).clicked() {
                *mode = Mode::Worktree;
            }
        });
        if choice::tile(ui, w, *mode == Mode::Shared, "Unity, Blender, other", "One card at a time.").clicked() {
            *mode = Mode::Shared;
        }
    });
}

fn how_many(ui: &mut Ui, p: &mut Project) {
    question(ui, "How many Claudes at once?");
    ui.horizontal(|ui| {
        for n in 1..=4 {
            if choice::pill(ui, p.max_workers == n, &n.to_string()).clicked() {
                p.max_workers = n;
            }
        }
        ui.label(widgets::faint("More is faster, and uses your Claude limit up faster."));
    });
}

#[cfg(test)]
mod tests {
    use egui_kittest::{Harness, kittest::Queryable};

    use super::*;

    #[test]
    fn a_press_picks_and_done_closes() {
        let project = Project {
            id: 1,
            name: "game".into(),
            path: "C:/game".into(),
            mode: Mode::Worktree,
            base_branch: "main".into(),
            max_workers: 1,
            running: false,
            auto_accept: false,
            model: "claude-opus-5-6".into(),
            effort: "medium".into(),
            notes: String::new(),
            docs: String::new(),
            game: String::new(),
            planner_session: None,
            planner_fork: false,
        };
        let draft = SettingsDraft { project, pause_at: 90, can_copy: true, more: false };
        let mut fonts = false;
        let mut h = Harness::builder().with_size(egui::vec2(900.0, 850.0)).build_ui_state(
            move |ui, (d, done): &mut (SettingsDraft, usize)| {
                if !std::mem::replace(&mut fonts, true) {
                    crate::ui::fonts::install(ui.ctx());
                    return ui.ctx().request_repaint();
                }
                let mut actions = Vec::new();
                show(ui.ctx(), d, &mut actions);
                *done += actions.len();
            },
            (draft, 0),
        );
        h.run();
        let mut press = |label: &str| {
            h.get_by_label_contains(label).click();
            h.run();
        };
        press("Just keep going");
        press("3");
        press("More options");
        press("Sonnet 5.6");
        press("Extra high");
        press("Done");
        let (d, done) = h.state();
        assert_eq!((d.project.auto_accept, d.project.max_workers, d.project.model.as_str(), *done), (true, 3, "claude-sonnet-5-6", 1));
        assert_eq!(d.project.effort, "xhigh");
    }
}
