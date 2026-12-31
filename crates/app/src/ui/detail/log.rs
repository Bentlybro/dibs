//! Everything the agents did, one line each. Click a line for the details.

use dibs_core::{
    Event, EventKind,
    steps::{self, Row},
    time,
};
use egui::{
    Align, Button, CursorIcon, FontId, Frame, Id, Label, Margin, RichText, ScrollArea, TextFormat, Ui,
    text::LayoutJob,
};

use super::{markdown, story, theme, widgets};

/// Drawing thousands of lines every frame is slow, so start with the latest.
const LATEST: usize = 200;
/// Tool output can be huge. This much is drawn; the rest is rarely of use.
const MOST: usize = 6000;

pub fn show(ui: &mut Ui, card: i64, events: &[Event], all: &mut bool) {
    let rows = steps::rows(events);
    let skip = if *all { 0 } else { rows.len().saturating_sub(LATEST) };
    ScrollArea::vertical().id_salt(("log", card)).auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        if rows.is_empty() {
            ui.label(widgets::faint("Nobody has worked on this yet."));
        }
        if skip > 0 && ui.button(format!("Show {skip} earlier lines")).clicked() {
            *all = true;
        }
        for row in &rows[skip..] {
            match row {
                Row::Did { call, result } => did(ui, call, *result),
                Row::Said(e) if e.kind == EventKind::Say => {
                    ui.push_id(e.id, |ui| markdown::show(ui, &e.body));
                }
                Row::Said(e) if steps::result_of(e.kind, &e.title).is_some() => did(ui, e, None),
                Row::Said(e) => {
                    ui.push_id(e.id, |ui| story::entry(ui, e, false));
                }
            }
        }
    });
}

/// One tool call: what it did, and inside it what went in and what came out.
fn did(ui: &mut Ui, call: &Event, result: Option<&Event>) {
    let id = Id::unique(("step", call.id));
    let mut open = ui.data(|d| d.get_temp(id).unwrap_or(false));
    let failed = [Some(call), result].into_iter().flatten().any(|e| e.kind == EventKind::Error);
    let step = steps::plain(&call.title);
    let mut job = LayoutJob::default();
    let mut add = |words: &str, color| {
        job.append(words, 0.0, TextFormat { font_id: FontId::proportional(13.0), color, valign: Align::Center, ..Default::default() });
    };
    let answer = steps::result_of(call.kind, &call.title).is_some();
    add(if answer { "Result" } else { &step.what }, if failed { theme::RED } else { theme::TEXT.gamma_multiply(0.85) });
    if failed {
        add("  failed", theme::RED);
    }
    let about = if answer { call.body.trim().lines().next().unwrap_or("Nothing") } else { &step.about };
    if !about.is_empty() {
        add(&format!("  {about}"), theme::FAINT);
    }
    let line = ui.add(Button::new(job).frame(false).truncate()).on_hover_cursor(CursorIcon::PointingHand);
    if line.on_hover_text(time::ago(call.ts)).clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(id, open));
    }
    if open {
        ui.push_id(call.id, |ui| {
            part(ui, "in", &call.body);
            match result {
                Some(r) => part(ui, "out", &r.body),
                None if answer => {}
                None => {
                    ui.label(widgets::faint("No result yet."));
                }
            }
        });
    }
}

fn part(ui: &mut Ui, name: &str, text: &str) {
    if text.trim().is_empty() {
        return;
    }
    let (shown, cut) = match text.char_indices().nth(MOST) {
        Some((at, _)) => (&text[..at], true),
        None => (text, false),
    };
    Frame::new().fill(theme::FIELD).corner_radius(8).inner_margin(Margin::symmetric(10, 7)).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ScrollArea::vertical().id_salt(name).max_height(260.0).auto_shrink([false, true]).show(ui, |ui| {
            ui.add(Label::new(RichText::new(shown).monospace().size(12.0)).wrap());
            if cut {
                ui.label(widgets::faint("There is more than fits here."));
            }
        });
    });
}
