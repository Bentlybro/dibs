//! Pick one of a few things by pressing it, instead of filling in a form.

use egui::{Button, Response, Stroke, TextStyle, Ui, text::LayoutJob, TextFormat, vec2};

use super::theme;

/// A big button with a line under it saying what you get.
pub fn tile(ui: &mut Ui, width: f32, on: bool, title: &str, what: &str) -> Response {
    let mut job = LayoutJob::default();
    let small = TextStyle::Small.resolve(ui.style());
    job.append(title, 0.0, TextFormat::simple(theme::bold(15.5), theme::TEXT));
    job.append(&format!("\n{what}"), 0.0, TextFormat::simple(small, theme::FAINT));
    // The empty text on the right pushes ours to the left.
    ui.add_sized(vec2(width, 66.0), look(Button::new(job).wrap().right_text(""), on))
}

/// A small one, for a row of short options.
pub fn pill(ui: &mut Ui, on: bool, text: &str) -> Response {
    ui.add(look(Button::new(text), on).min_size(vec2(44.0, 32.0)))
}

fn look(b: Button<'_>, on: bool) -> Button<'_> {
    let (fill, edge) = if on { (theme::BLUE.gamma_multiply(0.18), theme::BLUE) } else { (theme::TILE, theme::LINE) };
    b.fill(fill).stroke(Stroke::new(1.5, edge)).corner_radius(10)
}
