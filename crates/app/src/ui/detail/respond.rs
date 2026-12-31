//! What you can do with the card right now.

use dibs_core::{Card, NeedsReason, Status};
use egui::{CollapsingHeader, Frame, Margin, RichText, ScrollArea, Stroke, TextEdit, Ui};

use super::{DetailState, draft, markdown, now, theme, try_out, widgets};
use crate::app::{Action, BoardData};

pub fn show(ui: &mut Ui, data: &BoardData, c: &Card, state: &mut DetailState, actions: &mut Vec<Action>) {
    match c.status {
        Status::Idea | Status::Todo => {
            ui.horizontal(|ui| {
                if c.status == Status::Idea {
                    if widgets::primary(ui, "Move to Todo", theme::BLUE).clicked() {
                        actions.push(Action::Move(c.id, Status::Todo));
                    }
                } else if ui.button("Back to Ideas").clicked() {
                    actions.push(Action::Move(c.id, Status::Idea));
                }
                if c.is_rough() {
                    let tip = "The planner turns your words into a clear task. Your words stay on the card.";
                    if ui.button("Write it up").on_hover_text(tip).clicked() {
                        actions.push(Action::WriteUp(c.id));
                    }
                }
                if ui.button("Archive").clicked() {
                    actions.push(Action::Move(c.id, Status::Archived));
                    actions.push(Action::Select(None));
                }
            });
        }
        Status::Doing => now::show(ui, data, c, actions),
        Status::NeedsYou if c.try_out => try_out::show(ui, c, state, actions),
        Status::NeedsYou => needs_you(ui, c, state, actions),
        Status::Done => {
            if ui.button("Archive").on_hover_text("Takes it off the board. The work stays.").clicked() {
                actions.push(Action::ArchiveDone(c.id));
                actions.push(Action::Select(None));
            }
        }
        Status::Archived => {}
    }
}

fn needs_you(ui: &mut Ui, c: &Card, state: &mut DetailState, actions: &mut Vec<Action>) {
    let reason = c.reason.unwrap_or(NeedsReason::Stuck);
    let color = theme::reason_color(reason);
    Frame::new().fill(color.gamma_multiply(0.1)).stroke(Stroke::new(1.0, color.gamma_multiply(0.35))).corner_radius(12).inner_margin(Margin::same(14)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(reason.label()).font(theme::bold(15.0)).color(color));
        let room = (ui.available_height() * 0.45).max(160.0);
        ScrollArea::vertical().id_salt("needs").max_height(room).auto_shrink([false, true]).show(ui, |ui| {
            markdown::show(ui, &c.summary);
            if reason == NeedsReason::Review && !c.check_notes.is_empty() {
                CollapsingHeader::new("What the checker tested").id_salt(("check", c.id)).show(ui, |ui| {
                    markdown::show(ui, &c.check_notes);
                });
            }
        });
        let hint = match reason {
            NeedsReason::Review => "Want something changed? Say what.",
            NeedsReason::Question => "Your answer",
            _ => "Tell the worker what to do next.",
        };
        draft::removable(ui, &mut state.reply.images);
        let edit = TextEdit::multiline(&mut state.reply.text).hint_text(hint).desired_rows(2).desired_width(f32::INFINITY);
        // It grows with what you write, then scrolls, so the buttons stay in view.
        ScrollArea::vertical().id_salt("reply").max_height(180.0).show(ui, |ui| state.typing = ui.add(edit).has_focus());
        if !c.merge_problem.is_empty() {
            ui.label(RichText::new("Could not merge it").strong().color(theme::RED));
            ui.label(&c.merge_problem);
        }
        ui.horizontal(|ui| {
            if c.can_accept() {
                let label = if reason == NeedsReason::Review { "Accept" } else { "Accept anyway" };
                if widgets::primary(ui, label, theme::GREEN).clicked() {
                    actions.push(Action::Accept(c.id));
                }
            }
            let send = match reason {
                NeedsReason::Review => "Send back",
                NeedsReason::Question => "Send answer",
                _ => "Send",
            };
            if ui.add_enabled(!state.reply.is_empty(), egui::Button::new(send)).clicked() {
                actions.push(Action::Reply(c.id));
            }
            if reason == NeedsReason::Stopped && ui.button("Carry on").clicked() {
                actions.push(Action::CarryOn(c.id));
            }
        });
    });
}
