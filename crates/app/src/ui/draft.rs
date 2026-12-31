//! Text you are writing, with pictures.

use egui::{Color32, CornerRadius, Image, Rect, Sense, Stroke, StrokeKind, TextureFilter, TextureOptions, Ui, pos2, vec2};

use super::theme;
use crate::app::Action;

#[derive(Default)]
pub struct Draft {
    pub text: String,
    pub images: Vec<String>,
}

impl Draft {
    pub fn is_empty(&self) -> bool {
        self.text.trim().is_empty() && self.images.is_empty()
    }

    /// Words that couldn't be sent, back in the box before anything newer.
    pub fn give_back(&mut self, text: &str, images: Vec<String>) {
        self.text = if self.text.trim().is_empty() { text.into() } else { format!("{text}\n{}", self.text) };
        self.images.splice(0..0, images);
    }
}

pub const THUMB: f32 = 64.0;
const WIDE: f32 = THUMB * 1.4;

/// The pictures on a draft. Click one to take it off.
pub fn removable(ui: &mut Ui, images: &mut Vec<String>) {
    let mut gone = None;
    ui.horizontal_wrapped(|ui| {
        for (i, path) in images.iter().enumerate() {
            let (rect, r) = thumb(ui, path);
            if r.on_hover_text("Click to remove").clicked() {
                gone = Some(i);
            }
            cross(ui, rect);
        }
    });
    if let Some(i) = gone {
        images.remove(i);
    }
}

/// Pictures that are already sent. Click one to see it full size.
pub fn viewable(ui: &mut Ui, images: &[String], actions: &mut Vec<Action>) {
    if images.is_empty() {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for path in images {
            if thumb(ui, path).1.on_hover_text("Click to open").clicked() {
                actions.push(Action::ViewPicture(path.clone()));
            }
        }
    });
}

/// How wide a row of `n` pictures is.
pub fn row_width(ui: &Ui, n: usize) -> f32 {
    n as f32 * (WIDE + ui.spacing().item_spacing.x)
}

fn thumb(ui: &mut Ui, path: &str) -> (Rect, egui::Response) {
    let (rect, r) = ui.allocate_exact_size(vec2(WIDE, THUMB), Sense::click());
    ui.painter().rect_filled(rect, 8.0, theme::BG);
    picture(path)
        .maintain_aspect_ratio(true)
        .fit_to_exact_size(rect.size())
        .corner_radius(CornerRadius::same(8))
        .paint_at(ui, fit(ui, path, rect));
    let edge = if r.hovered() { theme::BLUE } else { theme::LINE };
    ui.painter().rect_stroke(rect, 8.0, Stroke::new(1.0, edge), StrokeKind::Inside);
    (rect, r.on_hover_cursor(egui::CursorIcon::PointingHand))
}

/// Windows paths need the third slash, or they are taken for a network share.
fn picture(path: &str) -> Image<'static> {
    Image::from_uri(format!("file:///{}", path.trim_start_matches('/')))
        .texture_options(TextureOptions::LINEAR.with_mipmap_mode(Some(TextureFilter::Linear)))
}

/// Where the picture goes inside its tile without stretching it.
fn fit(ui: &Ui, path: &str, tile: Rect) -> Rect {
    let size = picture(path).load_and_calc_size(ui, tile.size());
    Rect::from_center_size(tile.center(), size.unwrap_or(tile.size()))
}

fn cross(ui: &Ui, tile: Rect) {
    let c = pos2(tile.right() - 10.0, tile.top() + 10.0);
    ui.painter().circle_filled(c, 7.0, Color32::from_black_alpha(190));
    for d in [vec2(2.5, 2.5), vec2(2.5, -2.5)] {
        ui.painter().line_segment([c - d, c + d], Stroke::new(1.4, theme::TEXT));
    }
}
