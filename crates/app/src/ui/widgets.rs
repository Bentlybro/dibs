//! Small pieces used in several places.

use std::time::Duration;

use egui::{
    text::{LayoutJob, TextFormat, TextWrapping},
    Button, Color32, Frame, Id, Margin, Modal, Response, RichText, Role, Sense, Stroke, TextStyle, Ui, WidgetInfo, vec2};

use super::theme;

/// A filled button for the main thing to do.
pub fn primary(ui: &mut Ui, text: &str, color: Color32) -> Response {
    ui.add(Button::new(RichText::new(text).font(theme::bold(14.5)).color(theme::ON_COLOR)).fill(color))
}

pub fn faint(text: impl Into<String>) -> RichText {
    RichText::new(text).small().color(theme::FAINT)
}

/// A box in the middle of the window, with room around its contents.
pub fn dialog(name: &str) -> Modal {
    let frame = Frame::new()
        .fill(theme::COLUMN)
        .stroke(Stroke::new(1.0, theme::LINE))
        .corner_radius(16)
        .inner_margin(Margin::same(24));
    Modal::new(Id::unique(name)).frame(frame)
}

pub fn dot(ui: &mut Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(9.0, 9.0), Sense::hover());
    ui.painter().circle_filled(rect.center(), 4.0, color);
}

/// A dot that breathes, for something happening right now.
pub fn pulse(ui: &mut Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(12.0, 12.0), Sense::hover());
    let t = (ui.input(|i| i.time) * 0.8).fract() as f32;
    ui.painter().circle_filled(rect.center(), 3.0 + 4.0 * t, color.gamma_multiply(0.45 * (1.0 - t)));
    ui.painter().circle_filled(rect.center(), 3.5, color);
    // 20 frames a second is smooth enough, and light on the PC.
    ui.ctx().request_repaint_after(Duration::from_millis(50));
}

/// A small coloured label. It is one solid piece, so in a tight spot it moves
/// to the next line instead of breaking up its words.
pub fn tag(ui: &mut Ui, text: &str, color: Color32) {
    let font = TextStyle::Small.resolve(ui.style());
    // Never wider than its column: that would push the whole board sideways.
    let mut job = LayoutJob::single_section(text.into(), TextFormat::simple(font, color));
    job.wrap = TextWrapping::truncate_at_width((ui.max_rect().width() - 16.0).max(20.0));
    let words = ui.painter().layout_job(job);
    let (rect, r) = ui.allocate_exact_size(words.size() + vec2(16.0, 3.0), Sense::hover());
    r.widget_info(|| WidgetInfo::labeled(Role::Label, true, text));
    ui.painter().rect_filled(rect, 9.0, color.gamma_multiply(0.16));
    ui.painter().galley(rect.min + vec2(8.0, 1.5), words, color);
}
