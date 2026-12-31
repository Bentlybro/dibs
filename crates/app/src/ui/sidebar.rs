//! All your projects, always in view. A dot says how each one is doing.

use dibs_core::Project;
use egui::{Align, Color32, CursorIcon, Frame, Label, Layout, Margin, Response, RichText, ScrollArea, Sense, Ui, UiBuilder, WidgetInfo, vec2};

use super::{
    dreamport::Ask,
    far,
    icons::{self, Icon},
    theme, widgets, window,
};
use crate::app::{Action, BoardData, Machine};

const WIDTH: f32 = 216.0;
const ROW: f32 = 36.0;

/// `at` is the PC on screen: one of `others`, or this one.
pub fn show(ui: &mut Ui, data: &BoardData, others: &[Machine], at: Option<usize>, actions: &mut Vec<Action>) {
    let frame = Frame::new().fill(theme::COLUMN).inner_margin(Margin { left: 10, right: 10, top: 11, bottom: 12 });
    egui::Panel::left("sidebar").exact_size(WIDTH).resizable(false).show_separator_line(false).frame(frame).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 3.0;
        window::handle(ui, ui.max_rect());
        if row(ui, "All projects", at.is_none() && data.overview, data.calls(), |ui| icons::mark(ui, Icon::Grid, theme::FAINT)).clicked() {
            actions.extend([Action::Look(None), Action::ShowAll]);
        }
        ui.add_space(8.0);
        // From the bottom up, so the list gets what is left.
        ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
            if row(ui, "Help", false, 0, |ui| icons::mark(ui, Icon::Help, theme::FAINT)).clicked() {
                actions.push(Action::OpenHelp);
            }
            if row(ui, "Phone", false, 0, |ui| icons::mark(ui, Icon::Phone, theme::FAINT)).clicked() {
                actions.push(Action::OpenPhone);
            }
            if row(ui, "Other PCs", false, 0, |ui| icons::mark(ui, Icon::Screen, theme::FAINT)).clicked() {
                actions.push(Action::OpenConnect);
            }
            if row(ui, "Add a project", false, 0, |ui| icons::mark(ui, Icon::Plus, theme::FAINT)).clicked() {
                actions.push(Action::AddProject);
            }
            if row(ui, "Dreamports", false, 0, |ui| icons::mark(ui, Icon::Cube, theme::FAINT)).clicked() {
                actions.push(Action::Dreamport(Ask::Open));
            }
            ui.add_space(6.0);
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    for p in &data.projects {
                        if project(ui, data, p, at.is_none()) {
                            actions.extend([Action::Look(None), Action::OpenProject(p.id)]);
                        }
                    }
                    for (i, m) in others.iter().enumerate() {
                        ui.push_id(("pc", i), |ui| machine(ui, m, i, at == Some(i), actions));
                    }
                });
            });
        });
    });
}

/// Another PC: its name, and its projects under it.
fn machine(ui: &mut Ui, m: &Machine, i: usize, shown: bool, actions: &mut Vec<Action>) {
    ui.add_space(12.0);
    let here = shown && m.data.overview;
    let r = row(ui, &m.pc.name, here, 0, |ui| icons::mark(ui, Icon::Screen, far::color(m)));
    if r.on_hover_text(far::words(m)).clicked() {
        actions.extend([Action::Look(Some(i)), Action::ShowAll]);
    }
    for p in &m.data.projects {
        if project(ui, &m.data, p, shown) {
            actions.extend([Action::Look(Some(i)), Action::OpenProject(p.id)]);
        }
    }
}

/// True when pressed. `shown` is whether its PC is the one on screen.
fn project(ui: &mut Ui, data: &BoardData, p: &Project, shown: bool) -> bool {
    let here = shown && !data.overview && data.project().is_some_and(|x| x.id == p.id);
    let calls = data.needs_you(p.id);
    let working = data.all.get(&p.id).into_iter().flatten().filter(|c| data.live.contains(&c.id)).count();
    let planning = data.planners.contains_key(&p.id);
    let r = row(ui, &p.name, here, calls, |ui| {
        if working > 0 || planning {
            widgets::pulse(ui, if working > 0 { theme::BLUE } else { theme::VIOLET });
        } else {
            widgets::dot(ui, if calls > 0 { theme::AMBER } else { theme::FAINT.gamma_multiply(0.6) });
        }
    });
    let now = match (working, planning) {
        (0, true) => "The planner is thinking".into(),
        (0, false) if p.running => "Ready for cards".into(),
        (0, false) => "Workers are paused".into(),
        (1, _) => "1 worker is busy".into(),
        (n, _) => format!("{n} workers are busy"),
    };
    r.on_hover_text(format!("{now}\n{}", p.path)).clicked()
}

/// One line: a mark, a name, and how many cards need you.
fn row(ui: &mut Ui, name: &str, here: bool, calls: usize, mark: impl FnOnce(&mut Ui)) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width(), ROW), Sense::click());
    r.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, name));
    let back = match (here, r.hovered() || r.has_focus()) {
        (true, _) => theme::TILE_HOVER,
        (_, true) => theme::TILE,
        _ => Color32::TRANSPARENT,
    };
    ui.painter().rect_filled(rect, 9.0, back);
    let inside = UiBuilder::new().max_rect(rect.shrink2(vec2(10.0, 0.0))).layout(Layout::right_to_left(Align::Center));
    ui.scope_builder(inside, |ui| {
        if calls > 0 {
            widgets::tag(ui, &calls.to_string(), theme::AMBER);
        }
        ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
            let (spot, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
            let middle = UiBuilder::new().max_rect(spot).layout(Layout::centered_and_justified(egui::Direction::LeftToRight));
            ui.scope_builder(middle, mark);
            let color = if here { theme::TEXT } else { theme::TEXT.gamma_multiply(0.85) };
            ui.add(Label::new(RichText::new(name).font(theme::bold(14.5)).color(color)).truncate().selectable(false));
        });
    });
    r.on_hover_cursor(CursorIcon::PointingHand)
}
