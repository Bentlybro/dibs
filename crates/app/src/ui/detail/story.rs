//! The card's progress: only the parts worth reading.

use dibs_core::{Event, EventKind, time};
use egui::{CollapsingHeader, Color32, Label, RichText, ScrollArea, Sense, TextStyle, Ui, vec2};

use super::{markdown, theme, widgets};

/// Anything longer folds down to its title.
const SHORT: usize = 160;

pub fn show(ui: &mut Ui, card: i64, events: &[Event], open_result: bool) {
    ScrollArea::vertical().id_salt(("story", card)).auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
        ui.spacing_mut().item_spacing.y = 10.0;
        // The latest result is what you came for, so it starts open.
        let result = events.iter().rev().find(|e| e.is_highlight() && is_long(e)).filter(|_| open_result).map(|e| e.id);
        for e in events.iter().filter(|e| e.is_highlight()) {
            ui.push_id(e.id, |ui| entry(ui, e, result == Some(e.id)));
        }
    });
}

fn color(kind: EventKind) -> Color32 {
    match kind {
        EventKind::Board | EventKind::Tool => theme::FAINT,
        EventKind::Say => theme::TEXT,
        EventKind::Error => theme::RED,
        EventKind::Note => theme::BLUE,
        EventKind::You => theme::AMBER,
    }
}

/// A coloured dot and what happened, with anything long folded away.
pub fn entry(ui: &mut Ui, e: &Event, open: bool) {
    ui.horizontal_top(|ui| {
        let line = ui.text_style_height(&TextStyle::Body);
        let (spot, _) = ui.allocate_exact_size(vec2(9.0, line), Sense::hover());
        ui.painter().circle_filled(spot.center() + vec2(0.0, 1.5), 3.5, color(e.kind));
        ui.vertical(|ui| words(ui, e, open));
    });
}

fn is_long(e: &Event) -> bool {
    !e.title.is_empty() && e.body.len() > SHORT
}

fn words(ui: &mut Ui, e: &Event, open: bool) {
    let ink = match e.kind {
        EventKind::Board => theme::FAINT,
        EventKind::Error => theme::RED,
        _ => theme::TEXT,
    };
    let title = if e.title.is_empty() { e.body.as_str() } else { e.title.as_str() };
    let text = RichText::new(title).color(ink);
    let more = !e.title.is_empty() && !e.body.is_empty();
    if is_long(e) {
        // Level with the dot.
        ui.spacing_mut().interact_size.y = 0.0;
        ui.spacing_mut().button_padding.y = 0.0;
        CollapsingHeader::new(text).default_open(open).show(ui, |ui| markdown::show(ui, &e.body));
        return;
    }
    ui.add(Label::new(text).wrap()).on_hover_text(time::ago(e.ts));
    if more {
        ui.add(Label::new(widgets::faint(&e.body)).wrap());
    }
}
