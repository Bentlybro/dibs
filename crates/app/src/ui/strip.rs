//! A folded column: a thin strip with its name and how many cards it holds.

use std::f32::consts::FRAC_PI_2;

use dibs_core::Status;
use egui::{CursorIcon, Response, Role, Sense, Ui, WidgetInfo, epaint::TextShape, pos2, vec2};

use super::{theme, widgets};

pub const WIDTH: f32 = 38.0;

pub fn show(ui: &mut Ui, s: Status, count: usize, height: f32) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(WIDTH, height), Sense::click());
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, format!("{}, {count}, folded", s.label())));
    let calling = s == Status::NeedsYou && count > 0;
    let fill = if r.hovered() { theme::TILE } else { theme::COLUMN };
    ui.painter().rect_filled(rect, 10.0, fill);
    let ink = if calling { theme::AMBER } else { theme::FAINT };
    let mut top = rect.top() + 14.0;
    if count > 0 {
        let number = ui.painter().layout_no_wrap(count.to_string(), theme::bold(13.0), ink);
        ui.painter().galley(pos2(rect.center().x - number.size().x / 2.0, top), number, ink);
        top += 26.0;
    }
    let name = ui.painter().layout_no_wrap(s.label().into(), theme::bold(13.5), ink);
    // Turned a quarter, the text runs down from its top right corner.
    let at = pos2(rect.center().x + name.size().y / 2.0, top);
    ui.painter().add(TextShape::new(at, name, ink).with_angle(FRAC_PI_2));
    if count == 0 {
        return r.on_hover_text(widgets::faint("Opens by itself when there is a card in it."));
    }
    r.on_hover_cursor(CursorIcon::PointingHand).on_hover_text("Open this column")
}
