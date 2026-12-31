//! The first page: which game is it for, or which project do you have already?

use std::path::PathBuf;

use dibs_core::{steam::Game, time};
use egui::{Align, Label, Layout, RichText, ScrollArea, Sense, TextEdit, Ui, WidgetInfo, pos2, vec2};

use super::{
    super::choice,
    Ask, DreamportDraft, HEIGHT, Page, theme, widgets,
};
use crate::app::Action;

pub fn show(ui: &mut Ui, d: &mut DreamportDraft, actions: &mut Vec<Action>) {
    ui.label(RichText::new("Dreamports").font(theme::bold(20.0)));
    ui.add_space(8.0);
    // Changing the game of a project you picked: only games make sense.
    if !d.existing() {
        ui.horizontal(|ui| {
            for (page, name) in [(Page::Games, "Start a new one"), (Page::Worlds, "Bring in one I have")] {
                if choice::pill(ui, d.page == page, name).clicked() && d.page != page {
                    d.page = page;
                    d.search.clear();
                }
            }
        });
        ui.add_space(6.0);
    }
    let games = d.page == Page::Games;
    let (hint, about) = if games {
        ("Search your games", "Which game? These are the ones Steam has installed.")
    } else {
        ("Search your worlds", "Which project? The ones you used Claude in last come first.")
    };
    ui.label(widgets::faint(about));
    let search = ui.add(TextEdit::singleline(&mut d.search).hint_text(hint).desired_width(f32::INFINITY).margin(vec2(10.0, 8.0)));
    search.widget_info(|| WidgetInfo::labeled(egui::Role::TextInput, true, hint));
    ui.add_space(4.0);

    let find = d.search.trim().to_lowercase();
    let height = HEIGHT - 130.0;
    // By name too: some games share one folder.
    let mut picked: Option<(String, PathBuf)> = None;
    ScrollArea::vertical().id_salt(games).max_height(height).min_scrolled_height(height).auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        let rows: Vec<(&str, String, &PathBuf)> = if games {
            d.games.iter().map(|g| (g.name.as_str(), String::new(), &g.path)).collect()
        } else {
            let used = |at: Option<i64>| at.map(|t| format!("Claude, {}", time::ago(t))).unwrap_or_default();
            d.found.iter().map(|w| (w.name.as_str(), used(w.last_used), &w.path)).collect()
        };
        let mut any = false;
        for (name, note, path) in rows.into_iter().filter(|(name, ..)| name.to_lowercase().contains(&find)) {
            any = true;
            if row(ui, name, &note).on_hover_text(path.to_string_lossy()).clicked() {
                picked = Some((name.into(), path.clone()));
            }
        }
        if !any {
            ui.add(Label::new(widgets::faint("Nothing found. Pick it yourself below.")));
        }
    });
    if let Some((name, path)) = picked {
        if games {
            d.choose_game(Game { name, path });
        } else {
            d.choose_world(&path);
        }
    }

    ui.add_space(8.0);
    ui.horizontal(|ui| {
        ui.label(widgets::faint("Not in the list?"));
        if ui.button("Pick its folder").clicked() {
            actions.push(Action::Dreamport(if games { Ask::GameFolder } else { Ask::World }));
        }
        if games && ui.button(if cfg!(windows) { "Pick its .exe" } else { "Pick its program" }).clicked() {
            actions.push(Action::Dreamport(Ask::GameFile));
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button("Cancel").clicked() {
                actions.push(Action::Dreamport(Ask::Close));
            }
        });
    });
}

/// A name on the left, a note on the right.
fn row(ui: &mut Ui, name: &str, note: &str) -> egui::Response {
    let (rect, r) = ui.allocate_exact_size(vec2(ui.available_width() - 12.0, 36.0), Sense::click());
    r.widget_info(|| WidgetInfo::labeled(egui::Role::Button, true, name));
    let hot = r.hovered() || r.has_focus();
    ui.painter().rect_filled(rect, 9.0, if hot { theme::TILE_HOVER } else { theme::TILE });
    let y = rect.center().y;
    let note = ui.painter().layout_no_wrap(note.into(), egui::TextStyle::Small.resolve(ui.style()), theme::FAINT);
    let room = rect.width() - 36.0 - note.size().x;
    let mut job = egui::text::LayoutJob::simple_singleline(name.into(), theme::bold(14.5), theme::TEXT);
    job.wrap = egui::text::TextWrapping::truncate_at_width(room);
    let words = ui.painter().layout_job(job);
    ui.painter().galley(pos2(rect.left() + 12.0, y - words.size().y / 2.0), words, theme::TEXT);
    ui.painter().galley(pos2(rect.right() - 12.0 - note.size().x, y - note.size().y / 2.0), note, theme::FAINT);
    r.on_hover_cursor(egui::CursorIcon::PointingHand)
}
