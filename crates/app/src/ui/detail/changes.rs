//! The card's diff.

use egui::{Label, RichText, ScrollArea, TextStyle, Ui};

use super::{theme, widgets};

pub fn show(ui: &mut Ui, lines: &[String]) {
    if lines.is_empty() {
        ui.label(widgets::faint("No files changed."));
        return;
    }
    let height = ui.text_style_height(&TextStyle::Monospace);
    ui.spacing_mut().item_spacing.y = 1.0;
    ScrollArea::both().id_salt("diff").auto_shrink([false, false]).show_rows(ui, height, lines.len(), |ui, rows| {
        for line in &lines[rows] {
            let color = match line.as_bytes() {
                [b'+', b'+', b'+', ..] | [b'-', b'-', b'-', ..] | [b'd', b'i', b'f', b'f', ..] => theme::TEXT,
                [b'+', ..] => theme::GREEN,
                [b'-', ..] => theme::RED,
                [b'@', ..] => theme::BLUE,
                _ => theme::FAINT,
            };
            ui.add(Label::new(RichText::new(line).monospace().color(color)).extend());
        }
    });
}
