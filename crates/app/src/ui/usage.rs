//! Claude usage as small meters, or why nothing is starting.

use dibs_core::{time::now, usage::Window};
use egui::{RichText, Sense, Ui, vec2};

use super::{theme, widgets};
use crate::app::BoardData;

pub fn show(ui: &mut Ui, data: &BoardData) {
    if let Some(w) = data.usage.over(data.pause_at, now()) {
        let text = format!("Holding new cards: {} at {:.0}%, resets in {}", w.label(), w.used * 100.0, left(w));
        ui.label(RichText::new(text).color(theme::AMBER)).on_hover_text("Change the cut-off in Settings.");
        return;
    }
    for w in data.usage.windows.iter().filter(|w| w.resets_at > now()) {
        meter(ui, w, data.pause_at);
    }
}

fn meter(ui: &mut Ui, w: &Window, pause_at: i64) {
    let color = if w.used * 100.0 >= pause_at as f64 * 0.85 { theme::AMBER } else { theme::BLUE };
    // Laid out right to left, so the number comes first.
    ui.label(widgets::faint(format!("{:.0}%", w.used * 100.0)));
    let (r, bar) = ui.allocate_exact_size(vec2(84.0, 6.0), Sense::hover());
    ui.painter().rect_filled(r, 3.0, theme::LINE);
    let full = r.width() * w.used.clamp(0.0, 1.0) as f32;
    ui.painter().rect_filled(r.with_max_x(r.left() + full), 3.0, color);
    bar.on_hover_text(format!("Resets in {}. New cards hold at {pause_at}%.", left(w)));
    ui.label(widgets::faint(format!("Claude {}", w.label())));
    ui.add_space(10.0);
}

fn left(w: &Window) -> String {
    match (w.resets_at - now()).max(0) {
        s if s > 86_400 => format!("{} days", s / 86_400),
        s => format!("{}h {}m", s / 3600, s % 3600 / 60),
    }
}
