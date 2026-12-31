//! A list of earlier chats to tick: from Codex, or from Claude in another
//! folder. The planner gets to read what was said in them.

use std::collections::HashSet;

use dibs_core::{chats::Chat, time};
use egui::{Align, Checkbox, Context, Frame, Label, Layout, Margin, RichText, ScrollArea, Sense, TextEdit, Ui, WidgetInfo, vec2};

use super::{theme, widgets};
use crate::app::Action;

#[derive(Default)]
pub struct Older {
    pub chats: Vec<Chat>,
    /// Why some could not be listed.
    pub problem: Option<String>,
    pub search: String,
    pub picked: HashSet<String>,
}

impl Older {
    pub fn new((chats, problem): (Vec<Chat>, Option<String>)) -> Self {
        Self { chats, problem, ..Default::default() }
    }

    pub fn chosen(&self) -> Vec<Chat> {
        self.chats.iter().filter(|c| self.picked.contains(&c.id)).cloned().collect()
    }

    pub fn near(&self) -> usize {
        self.chats.iter().filter(|c| c.near).count()
    }
}

pub fn show(ui: &mut Ui, o: &mut Older, height: f32) {
    const HINT: &str = "Search your older chats";
    let search = ui.add(TextEdit::singleline(&mut o.search).hint_text(HINT).desired_width(f32::INFINITY).margin(vec2(10.0, 8.0)));
    search.widget_info(|| WidgetInfo::labeled(egui::Role::TextInput, true, HINT));
    if let Some(why) = &o.problem {
        ui.label(RichText::new(why).color(theme::AMBER));
    }
    ui.add_space(4.0);
    let find = o.search.trim().to_lowercase();
    let Older { chats, picked, .. } = o;
    let mut found = chats.iter().filter(|c| c.title.to_lowercase().contains(&find) || c.folder.to_string_lossy().to_lowercase().contains(&find)).peekable();
    ScrollArea::vertical().id_salt("older").max_height(height).min_scrolled_height(height).auto_shrink([false, false]).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        if found.peek().is_none() {
            ui.label(widgets::faint("Nothing found."));
        }
        // Those that look like this project are first in the list already.
        let mut last = None;
        for c in found {
            if last != Some(c.near) {
                ui.add_space(4.0);
                ui.label(widgets::faint(if c.near { "Probably about this project" } else { "Everything else, newest first" }));
                last = Some(c.near);
            }
            row(ui, c, picked);
        }
    });
}

fn row(ui: &mut Ui, c: &Chat, picked: &mut HashSet<String>) {
    let mut on = picked.contains(&c.id);
    let place = c.folder.file_name().unwrap_or(c.folder.as_os_str()).to_string_lossy();
    let r = Frame::new().fill(theme::TILE).corner_radius(9).inner_margin(Margin::symmetric(12, 7)).show(ui, |ui| {
        ui.set_width(ui.available_width() - 12.0);
        ui.horizontal(|ui| {
            ui.set_min_height(38.0);
            let tick = ui.add(Checkbox::without_text(&mut on));
            tick.widget_info(|| WidgetInfo::selected(egui::Role::CheckBox, true, on, &c.title));
            ui.with_layout(Layout::top_down(Align::Min), |ui| {
                ui.spacing_mut().item_spacing.y = 1.0;
                ui.add(Label::new(RichText::new(&c.title).font(theme::bold(14.5))).truncate().selectable(false));
                let about = format!("{}, {}, in {place}", c.source.name(), time::ago(c.last_used));
                ui.add(Label::new(widgets::faint(about)).truncate().selectable(false));
            });
        });
    });
    // The whole row ticks it, not only the small box.
    let row = ui.interact(r.response.rect, ui.scope_id().with(&c.id), Sense::click()).on_hover_text(c.folder.to_string_lossy());
    if row.on_hover_cursor(egui::CursorIcon::PointingHand).clicked() {
        on = !on;
    }
    if on { picked.insert(c.id.clone()) } else { picked.remove(&c.id) };
}

/// Shown while they are being read. Long Codex chats can take half a minute.
pub fn reading(ctx: &Context, count: usize, actions: &mut Vec<Action>) {
    widgets::dialog("reading").show(ctx, |ui| {
        ui.set_width(380.0);
        ui.horizontal(|ui| {
            widgets::pulse(ui, theme::BLUE);
            let what = if count == 1 { "Reading the older chat".into() } else { format!("Reading {count} older chats") };
            ui.label(RichText::new(what).font(theme::bold(17.0)));
        });
        ui.label(widgets::faint("Very long ones can take half a minute."));
        ui.add_space(6.0);
        if ui.button("Cancel").clicked() {
            actions.push(Action::StopReading);
        }
    });
}

#[cfg(test)]
mod tests;
