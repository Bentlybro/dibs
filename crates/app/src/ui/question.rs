//! A question from the planner, answered with one press.

use dibs_core::{NeedsReason, Question};
use egui::{Button, Frame, Id, Label, Margin, RichText, Stroke, TextEdit, Ui, WidgetInfo, vec2};

use super::{theme, widgets};
use crate::app::Action;

pub fn show(ui: &mut Ui, q: &Question, actions: &mut Vec<Action>) {
    let color = theme::reason_color(NeedsReason::Question);
    let frame = Frame::new().fill(theme::TILE).stroke(Stroke::new(1.0, color.gamma_multiply(0.45))).corner_radius(10).inner_margin(Margin::symmetric(13, 10));
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 6.0;
        ui.add(Label::new(RichText::new(&q.text).font(theme::bold(14.5))).wrap());
        widgets::tag(ui, "The planner asks", color);
        for c in &q.choices {
            if wide(ui, c).clicked() {
                actions.push(Action::Answer(q.id, c.clone()));
            }
        }
        // What you type is kept here until you send it.
        let key = Id::unique(("answer", q.id));
        let own: Option<String> = ui.data(|d| d.get_temp(key)).or_else(|| q.choices.is_empty().then(String::new));
        match own {
            None => {
                if wide(ui, "Something else").clicked() {
                    ui.data_mut(|d| d.insert_temp(key, String::new()));
                }
            }
            Some(mut words) => {
                let r = ui.add(TextEdit::multiline(&mut words).hint_text("Your answer").desired_rows(2).desired_width(f32::INFINITY));
                r.widget_info(|| WidgetInfo::labeled(egui::Role::MultilineTextInput, true, "Your answer"));
                let full = !words.trim().is_empty();
                if ui.add_enabled(full, Button::new("Send answer")).clicked() {
                    actions.push(Action::Answer(q.id, words.clone()));
                }
                ui.data_mut(|d| d.insert_temp(key, words));
            }
        }
        if ui.small_button("Skip").on_hover_text("The planner goes with its own guess.").clicked() {
            actions.push(Action::SkipQuestion { id: q.id, project: q.project_id });
        }
    });
}

fn wide(ui: &mut Ui, text: &str) -> egui::Response {
    let b = Button::new(text).wrap().fill(theme::TILE_HOVER).stroke(Stroke::new(1.0, theme::LINE)).corner_radius(9);
    ui.add(b.min_size(vec2(ui.available_width(), 32.0)))
}

#[cfg(test)]
mod tests {
    use egui_kittest::{Harness, kittest::Queryable};

    use super::*;

    #[test]
    fn a_press_or_your_own_words() {
        let q = Question { id: 7, project_id: 1, ts: 0, text: "Start in the cryo room?".into(), choices: vec!["Yes".into(), "No".into()] };
        let mut h = Harness::builder().with_size(vec2(200.0, 420.0)).build_ui_state(
            |ui, s: &mut (Vec<String>, bool)| {
                if !std::mem::replace(&mut s.1, true) {
                    crate::ui::fonts::install(ui.ctx());
                    return ui.ctx().request_repaint();
                }
                let mut actions = Vec::new();
                show(ui, &q, &mut actions);
                s.0.extend(actions.into_iter().filter_map(|a| match a {
                    Action::Answer(7, words) => Some(words),
                    Action::SkipQuestion { id: 7, project: 1 } => Some("skipped".into()),
                    _ => None,
                }));
            },
            (Vec::new(), false),
        );
        h.run();
        h.get_by_label("Yes").click();
        h.run();
        h.get_by_label("Something else").click();
        h.run();
        h.get_by_label("Your answer").focus();
        h.run();
        h.get_by_label("Your answer").type_text("In the med bay");
        h.run();
        h.get_by_label("Send answer").click();
        h.run();
        h.get_by_label("Skip").click();
        h.run();
        assert_eq!(h.state().0, ["Yes", "In the med bay", "skipped"]);
    }
}
