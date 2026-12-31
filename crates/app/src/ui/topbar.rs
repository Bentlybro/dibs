//! What you are looking at, and what you can do with it.

use egui::{Align, Frame, Label, Layout, Margin, RichText, Ui, vec2};

use super::{
    icons::{self, Icon},
    theme, usage, window,
};
use crate::app::{Action, BoardData, Machine};

/// `far` is the other PC on screen, and `calls` counts what needs you on all of them.
pub fn show(ui: &mut Ui, data: &BoardData, far: Option<&Machine>, hidden: bool, calls: usize, actions: &mut Vec<Action>) {
    let frame = Frame::new().fill(theme::BG).inner_margin(Margin { left: 16, right: 16, top: 12, bottom: 12 });
    egui::Panel::top("topbar").show_separator_line(false).frame(frame).show(ui, |ui| {
        window::handle(ui, ui.max_rect().expand2(vec2(16.0, 12.0)));
        // A set height keeps everything centred on one line.
        ui.allocate_ui_with_layout(vec2(ui.available_width() - window::ROOM, 34.0), Layout::left_to_right(Align::Center), |ui| {
            let r = icons::button(ui, Icon::Sidebar, if hidden { "Show the sidebar (Ctrl+B)" } else { "Hide the sidebar (Ctrl+B)" });
            if hidden && calls > 0 {
                // Something needs you, maybe in a project you can't see now.
                ui.painter().circle_filled(r.rect.right_top() + vec2(-6.0, 7.0), 3.5, theme::AMBER);
            }
            if r.clicked() {
                actions.push(Action::ToggleSidebar);
            }
            let open = data.project().filter(|_| !data.overview);
            let name = open.map_or("All projects", |p| p.name.as_str());
            let title = ui.add(Label::new(RichText::new(name).font(theme::bold(20.0))).selectable(false));
            if let Some(m) = far {
                super::far::badge(ui, m);
            }
            let Some(p) = open else {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| usage::show(ui, data));
                return;
            };
            title.on_hover_text(&p.path);
            ui.add_space(6.0);
            if p.running {
                let tip = "Whoever is working finishes their part. Nobody new starts.";
                if icons::labeled(ui, Icon::Pause, "Pause workers", None, true).on_hover_text(tip).clicked() {
                    actions.push(Action::SetRunning(p.id, false));
                }
            } else if icons::labeled(ui, Icon::Play, "Start workers", Some(theme::GREEN), true).clicked() {
                actions.push(Action::SetRunning(p.id, true));
            }
            let finishing: Vec<_> = data.cards.iter().filter(|c| !p.running && data.live.contains(&c.id)).map(|c| format!("#{}", c.id)).collect();
            if !finishing.is_empty() {
                let word = if finishing.len() == 1 { "is" } else { "are" };
                let words = format!("Pausing, {} {word} finishing", finishing.join(", "));
                ui.label(RichText::new(words).color(theme::AMBER)).on_hover_text("To end it right now, open the card and press Stop.");
            }
            // Those are files on the other PC.
            let tip = "Carry on a Claude session, or let the planner read a Codex chat.";
            if far.is_none() && icons::labeled(ui, Icon::Chat, "Earlier chats", None, true).on_hover_text(tip).clicked() {
                actions.push(Action::OpenSessions);
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if icons::button(ui, Icon::Sliders, "Settings").clicked() {
                    actions.push(Action::OpenSettings);
                }
                usage::show(ui, data);
            });
        });
    });
}
