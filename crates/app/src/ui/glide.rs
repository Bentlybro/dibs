//! When a card changes column, a copy of it glides from the old place to the
//! new one, so you see what moved.

use dibs_core::{Card, Status};
use egui::{Align2, Id, LayerId, Order, Rect, Stroke, StrokeKind, Ui, emath::easing::cubic_in_out};

use super::theme;

const SECONDS: f64 = 0.45;

#[derive(Clone, Copy)]
struct Place {
    status: Status,
    rect: Rect,
    /// Where it came from and when it left.
    flight: Option<(Rect, f64)>,
}

/// Call for every tile, every frame, with where it was drawn.
pub fn track(ui: &Ui, card: &Card, rect: Rect) {
    let ctx = ui.ctx();
    let key = Id::unique(("glide", card.id));
    let time = ui.input(|i| i.time);
    let before = ctx.data(|d| d.get_temp::<Place>(key));
    let flight = match before {
        Some(p) if p.status != card.status => Some((p.rect, time)),
        Some(p) => p.flight.filter(|(_, left)| time - left < SECONDS),
        None => None,
    };
    ctx.data_mut(|d| d.insert_temp(key, Place { status: card.status, rect, flight }));
    if let Some((from, left)) = flight {
        let t = cubic_in_out(((time - left) / SECONDS) as f32);
        paint(ui, card, Rect::from_min_max(from.min.lerp(rect.min, t), from.max.lerp(rect.max, t)));
        ctx.request_repaint();
    }
}

/// You let go of a card held at `from`. It glides to wherever it ends up:
/// its new column, or back where it was.
pub fn let_go(ui: &Ui, card: &Card, from: Rect) {
    let time = ui.input(|i| i.time);
    let place = Place { status: card.status, rect: from, flight: Some((from, time)) };
    ui.ctx().data_mut(|d| d.insert_temp(Id::unique(("glide", card.id)), place));
    ui.ctx().request_repaint();
}

fn paint(ui: &Ui, card: &Card, at: Rect) {
    let p = ui.ctx().layer_painter(LayerId::new(Order::Tooltip, Id::unique("glide")));
    p.rect(at, 10.0, theme::TILE_HOVER, Stroke::new(1.5, theme::column_color(card.status)), StrokeKind::Inside);
    p.with_clip_rect(at.shrink(8.0)).text(at.min + egui::vec2(14.0, 10.0), Align2::LEFT_TOP, &card.title, theme::bold(14.5), theme::TEXT);
}
