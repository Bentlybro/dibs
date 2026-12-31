//! The five columns.

use dibs_core::{Question, Status};
use egui::{CursorIcon, Frame, Margin, Response, RichText, Role, ScrollArea, Sense, Ui, WidgetInfo, pos2, vec2};

use super::{card_tile, drag::{self, Dragged}, picked, question, strip, theme, widgets};
use crate::app::{Action, BoardData};

const GAP: f32 = 14.0;
/// How far an open column may shrink and grow.
const NARROW: f32 = 148.0;
const WIDE: f32 = 400.0;

pub fn show(ui: &mut Ui, data: &BoardData, actions: &mut Vec<Action>) {
    let margin = Margin { left: 14, right: 14, top: 2, bottom: 14 };
    egui::CentralPanel::default().frame(Frame::new().fill(theme::BG).inner_margin(margin)).show(ui, |ui| {
        if data.project().is_none() {
            return welcome(ui, actions);
        }
        let open = Status::COLUMNS.iter().filter(|s| !data.is_folded(**s)).count();
        let gaps = GAP * (Status::COLUMNS.len() - 1) as f32;
        let strips = strip::WIDTH * (Status::COLUMNS.len() - open) as f32;
        let width = ((ui.available_width() - gaps - strips) / open.max(1) as f32).floor().clamp(NARROW, WIDE);
        let height = ui.available_height().floor();
        picked::show(ui, data, ui.available_rect_before_wrap(), actions);
        ScrollArea::horizontal().auto_shrink([false, false]).show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = GAP;
                for s in Status::COLUMNS {
                    if data.is_folded(s) {
                        let r = strip::show(ui, s, data.in_column(s).len() + asked(data, s).len(), height);
                        dropped(ui, &r, data, s, actions);
                        if r.clicked() && !(data.in_column(s).is_empty() && asked(data, s).is_empty()) {
                            actions.push(Action::Fold(s));
                        }
                    } else {
                        let size = vec2(width, height);
                        ui.allocate_ui(size, |ui| column(ui, data, s, size, actions));
                    }
                }
            });
        });
    });
}

/// Only Needs you has questions in it.
fn asked(data: &BoardData, s: Status) -> &[Question] {
    data.project().filter(|_| s == Status::NeedsYou).map_or(&[], |p| data.asked(p.id))
}

fn column(ui: &mut Ui, data: &BoardData, s: Status, size: egui::Vec2, actions: &mut Vec<Action>) {
    let (cards, asked) = (data.in_column(s), asked(data, s));
    let shown = ui.vertical(|ui| {
        ui.set_width(size.x);
        ui.set_height(size.y);
        header(ui, s, cards.len() + asked.len(), actions);
        if cards.is_empty() && asked.is_empty() {
            ui.label(widgets::faint(empty_text(s)));
        }
        ScrollArea::vertical().id_salt(s.key()).auto_shrink([false, false]).show(ui, |ui| {
            for q in asked {
                question::show(ui, q, actions);
            }
            for c in cards {
                card_tile::show(ui, data, c, actions);
            }
        });
    });
    dropped(ui, &shown.response, data, s, actions);
}

/// You can drag between Ideas and Todo; the board moves everything else.
fn dropped(ui: &Ui, r: &Response, data: &BoardData, s: Status, actions: &mut Vec<Action>) {
    if !matches!(s, Status::Idea | Status::Todo) {
        return;
    }
    drag::target(ui, r);
    if let Some(card) = r.dnd_release_payload::<Dragged>()
    {
        // Dragging a picked card brings the others along.
        actions.push(if data.marked.contains(&card.0) { Action::MoveMarked(s) } else { Action::Move(card.0, s) });
    }
}

/// The name and the count. Click it to fold the column away.
fn header(ui: &mut Ui, s: Status, count: usize, actions: &mut Vec<Action>) {
    let ink = match s {
        Status::NeedsYou if count > 0 => theme::AMBER,
        _ => theme::TEXT,
    };
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::click());
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("Fold {}", s.label())));
    let name = ui.painter().layout_no_wrap(s.label().into(), theme::bold(15.0), ink);
    let number = ui.painter().layout_no_wrap(count.to_string(), theme::bold(13.0), theme::FAINT);
    let (left, middle, next) = (rect.left() + 3.0, rect.center().y, name.size().x + 11.0);
    ui.painter().galley(pos2(left, middle - name.size().y / 2.0), name, ink);
    if count > 0 {
        ui.painter().galley(pos2(left + next, middle - number.size().y / 2.0), number, theme::FAINT);
        if r.on_hover_cursor(CursorIcon::PointingHand).on_hover_text("Fold this column away").clicked() {
            actions.push(Action::Fold(s));
        }
    }
}

fn empty_text(s: Status) -> &'static str {
    match s {
        Status::Idea => "Loose thoughts wait here.",
        Status::Todo => "Workers take cards from here.",
        Status::Doing => "Nobody is working right now.",
        Status::NeedsYou => "Nothing needs you.",
        _ => "Finished cards land here.",
    }
}

fn welcome(ui: &mut Ui, actions: &mut Vec<Action>) {
    ui.add_space(ui.available_height() * 0.3);
    ui.vertical_centered(|ui| {
        ui.label(RichText::new("What are you working on?").font(theme::bold(24.0)));
        ui.label("Each project gets its own board, all in this one window.");
        if widgets::primary(ui, "Add your projects", theme::BLUE).clicked() {
            actions.push(Action::AddProject);
        }
    });
}
