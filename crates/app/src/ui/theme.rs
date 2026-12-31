use dibs_core::{Card, NeedsReason, Status};
use egui::{Color32, CornerRadius, FontFamily, FontId, TextStyle, Visuals};

/// The pane beside the board: a card, or the planner chat.
pub const SIDE: f32 = 440.0;

const fn rgb(r: u8, g: u8, b: u8) -> Color32 {
    Color32::from_rgb(r, g, b)
}

pub const BG: Color32 = rgb(9, 10, 12);
pub const COLUMN: Color32 = rgb(15, 16, 19);
pub const TILE: Color32 = rgb(22, 24, 28);
pub const TILE_HOVER: Color32 = rgb(30, 32, 38);
/// A card you picked together with others.
pub const PICKED: Color32 = rgb(28, 38, 56);
pub const FIELD: Color32 = rgb(19, 20, 24);
pub const LINE: Color32 = rgb(38, 41, 48);
pub const TEXT: Color32 = rgb(229, 231, 236);
pub const FAINT: Color32 = rgb(136, 141, 153);
pub const BLUE: Color32 = rgb(112, 170, 255);
pub const VIOLET: Color32 = rgb(167, 139, 250);
pub const GREEN: Color32 = rgb(74, 208, 147);
pub const AMBER: Color32 = rgb(250, 184, 76);
pub const RED: Color32 = rgb(250, 113, 116);
pub const ON_COLOR: Color32 = rgb(9, 10, 12);

/// Segoe UI Semibold, for titles and buttons.
pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(super::fonts::BOLD.into()))
}

pub fn column_color(s: Status) -> Color32 {
    match s {
        Status::Doing => BLUE,
        Status::NeedsYou => AMBER,
        Status::Done => GREEN,
        Status::Idea => VIOLET,
        _ => FAINT,
    }
}

pub fn reason_color(r: NeedsReason) -> Color32 {
    match r {
        NeedsReason::Review => GREEN,
        NeedsReason::Question => AMBER,
        NeedsReason::Stuck => RED,
        NeedsReason::Stopped => FAINT,
    }
}

/// The colour of a card that needs you.
pub fn call_color(c: &Card) -> Color32 {
    if c.try_out { BLUE } else { c.reason.map_or(FAINT, reason_color) }
}

pub fn apply(ctx: &egui::Context) {
    ctx.set_theme(egui::Theme::Dark);
    let mut v = Visuals::dark();
    v.panel_fill = BG;
    v.window_fill = COLUMN;
    v.extreme_bg_color = FIELD;
    v.selection.bg_fill = rgb(37, 47, 66);
    v.selection.stroke.color = TEXT;
    v.hyperlink_color = BLUE;
    v.override_text_color = Some(TEXT);
    for w in [&mut v.widgets.noninteractive, &mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active] {
        w.corner_radius = CornerRadius::same(8);
    }
    v.widgets.noninteractive.bg_stroke.color = LINE;
    v.widgets.inactive.weak_bg_fill = TILE;
    v.widgets.hovered.weak_bg_fill = TILE_HOVER;
    v.widgets.active.weak_bg_fill = LINE;
    v.window_stroke.color = LINE;
    ctx.set_visuals(v);
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 8.0);
        s.spacing.button_padding = egui::vec2(11.0, 6.0);
        for (style, size, family) in [
            (TextStyle::Body, 14.5, FontFamily::Proportional),
            (TextStyle::Button, 14.5, FontFamily::Proportional),
            (TextStyle::Heading, 18.0, FontFamily::Proportional),
            (TextStyle::Small, 12.5, FontFamily::Proportional),
            (TextStyle::Monospace, 13.0, FontFamily::Monospace),
        ] {
            s.text_styles.insert(style, FontId::new(size, family));
        }
    });
}
