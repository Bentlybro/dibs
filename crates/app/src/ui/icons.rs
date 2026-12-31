//! Icons drawn with lines, so there are no emoji or icon fonts.

use egui::{Color32, CursorIcon, Painter, Rect, Response, Role, Sense, Shape, Stroke, Ui, WidgetInfo, pos2, vec2};

use super::theme;

#[derive(Clone, Copy)]
pub enum Icon {
    Play,
    Pause,
    Chat,
    Sliders,
    Close,
    Send,
    Plus,
    Grid,
    Phone,
    Picture,
    Grow,
    Shrink,
    Cube,
    Check,
    Sidebar,
    Screen,
    Help,
}

/// A square button with only an icon. `name` is its tooltip and spoken name.
pub fn button(ui: &mut Ui, icon: Icon, name: &str) -> Response {
    let (rect, r) = ui.allocate_exact_size(vec2(32.0, 32.0), Sense::click());
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    if r.hovered() || r.has_focus() {
        ui.painter().rect_filled(rect, 8.0, theme::TILE_HOVER);
    }
    paint(ui.painter(), rect.shrink(9.0), icon, theme::TEXT);
    r.on_hover_cursor(CursorIcon::PointingHand).on_hover_text(name)
}

/// Just the icon, as big as text.
pub fn mark(ui: &mut Ui, icon: Icon, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(vec2(16.0, 16.0), Sense::hover());
    paint(ui.painter(), rect.shrink(1.5), icon, color);
}

/// A button with an icon and words. With a `fill` it is the main thing to do.
pub fn labeled(ui: &mut Ui, icon: Icon, text: &str, fill: Option<Color32>, enabled: bool) -> Response {
    let ink = if fill.is_some() && enabled { theme::ON_COLOR } else { theme::TEXT };
    let ink = if enabled { ink } else { ink.gamma_multiply(0.5) };
    let words = ui.painter().layout_no_wrap(text.into(), theme::bold(14.0), ink);
    let sense = if enabled { Sense::click() } else { Sense::hover() };
    let (rect, r) = ui.allocate_exact_size(vec2(words.size().x + 44.0, 34.0), sense);
    r.widget_info(|| WidgetInfo::labeled(Role::Button, enabled, text));
    let hot = enabled && (r.hovered() || r.has_focus());
    let back = match fill {
        Some(_) if !enabled => theme::TILE,
        Some(c) if hot => c.lerp_to_gamma(Color32::WHITE, 0.18),
        Some(c) => c,
        None if hot => theme::TILE_HOVER,
        // Quiet until you point at it.
        None => Color32::TRANSPARENT,
    };
    ui.painter().rect_filled(rect, 9.0, back);
    let mark = Rect::from_center_size(pos2(rect.left() + 19.0, rect.center().y), vec2(13.0, 13.0));
    paint(ui.painter(), mark, icon, ink);
    ui.painter().galley(pos2(rect.left() + 32.0, rect.center().y - words.size().y / 2.0), words, ink);
    if enabled { r.on_hover_cursor(CursorIcon::PointingHand) } else { r }
}

fn paint(p: &Painter, r: Rect, icon: Icon, color: Color32) {
    let s = Stroke::new(1.7, color);
    let c = r.center();
    match icon {
        Icon::Help => {
            p.circle_stroke(c, r.width() * 0.5, s);
            let top = c - vec2(0.0, r.height() * 0.12);
            p.line_segment([top - vec2(r.width() * 0.14, 0.02), top + vec2(0.0, -r.height() * 0.13)], s);
            p.line_segment([top + vec2(0.0, -r.height() * 0.13), top + vec2(r.width() * 0.14, 0.0)], s);
            p.line_segment([top + vec2(r.width() * 0.14, 0.0), c + vec2(0.0, r.height() * 0.08)], s);
            p.circle_filled(c + vec2(0.0, r.height() * 0.27), 1.1, color);
        }
        Icon::Screen => {
            let screen = Rect::from_min_max(r.left_top(), pos2(r.right(), r.bottom() - r.height() * 0.3));
            p.rect_stroke(screen, 2.0, s, egui::StrokeKind::Middle);
            p.line_segment([pos2(c.x, screen.bottom()), pos2(c.x, r.bottom())], s);
            p.line_segment([pos2(c.x - r.width() * 0.25, r.bottom()), pos2(c.x + r.width() * 0.25, r.bottom())], s);
        }
        Icon::Play => {
            let points = vec![r.left_top() + vec2(1.5, 0.0), pos2(r.right(), c.y), r.left_bottom() + vec2(1.5, 0.0)];
            p.add(Shape::convex_polygon(points, color, Stroke::NONE));
        }
        Icon::Pause => {
            for x in [r.left() + 3.5, r.right() - 3.5] {
                p.rect_filled(Rect::from_center_size(pos2(x, c.y), vec2(3.5, r.height())), 1.0, color);
            }
        }
        Icon::Chat => {
            let bubble = Rect::from_min_max(r.min, pos2(r.right(), r.bottom() - 3.0));
            p.rect_stroke(bubble, 3.0, s, egui::StrokeKind::Middle);
            p.line(vec![pos2(r.left() + 3.0, bubble.bottom()), pos2(r.left() + 3.0, r.bottom() + 1.0), pos2(r.left() + 7.0, bubble.bottom())], s);
        }
        Icon::Sliders => {
            for (y, x) in [(0.15, 0.7), (0.5, 0.3), (0.85, 0.6)] {
                let y = r.top() + r.height() * y;
                p.line_segment([pos2(r.left(), y), pos2(r.right(), y)], s);
                p.circle_filled(pos2(r.left() + r.width() * x, y), 2.8, color);
            }
        }
        Icon::Close => {
            p.line_segment([r.left_top(), r.right_bottom()], s);
            p.line_segment([r.right_top(), r.left_bottom()], s);
        }
        Icon::Phone => {
            let body = Rect::from_center_size(c, vec2(r.width() * 0.68, r.height() + 2.0));
            p.rect_stroke(body, 2.5, s, egui::StrokeKind::Middle);
            p.line_segment([pos2(c.x - 1.5, body.bottom() - 2.8), pos2(c.x + 1.5, body.bottom() - 2.8)], s);
        }
        Icon::Grid => {
            for (x, y) in [(0.0, 0.0), (0.58, 0.0), (0.0, 0.58), (0.58, 0.58)] {
                let at = r.min + vec2(r.width() * x, r.height() * y);
                p.rect_stroke(egui::Rect::from_min_size(at, r.size() * 0.42), 1.5, s, egui::StrokeKind::Middle);
            }
        }
        Icon::Plus => {
            p.line_segment([pos2(r.left(), c.y), pos2(r.right(), c.y)], s);
            p.line_segment([pos2(c.x, r.top()), pos2(c.x, r.bottom())], s);
        }
        Icon::Picture => {
            p.rect_stroke(r, 2.5, s, egui::StrokeKind::Middle);
            p.circle_filled(r.min + vec2(4.5, 4.5), 1.7, color);
            let hills = [(0.0, 0.85), (0.38, 0.5), (0.6, 0.72), (0.78, 0.55), (1.0, 0.8)];
            p.line(hills.map(|(x, y)| r.min + vec2(r.width() * x, r.height() * y)).to_vec(), s);
        }
        // Two corners, pointing out or in.
        Icon::Grow | Icon::Shrink => {
            let arm = r.width() * 0.4;
            for (corner, dir) in [(r.right_top(), vec2(-1.0, 1.0)), (r.left_bottom(), vec2(1.0, -1.0))] {
                let tip = if matches!(icon, Icon::Grow) { corner } else { corner + dir * arm };
                let back = if matches!(icon, Icon::Grow) { dir } else { -dir };
                p.line(vec![tip + vec2(back.x * arm, 0.0), tip, tip + vec2(0.0, back.y * arm)], s);
            }
        }
        Icon::Cube => {
            let at = |x: f32, y: f32| r.min + vec2(r.width() * x, r.height() * y);
            let edge = [(0.5, 0.0), (0.95, 0.25), (0.95, 0.75), (0.5, 1.0), (0.05, 0.75), (0.05, 0.25)];
            p.add(Shape::closed_line(edge.map(|(x, y)| at(x, y)).to_vec(), s));
            for (x, y) in [(0.05, 0.25), (0.95, 0.25), (0.5, 1.0)] {
                p.line_segment([at(0.5, 0.5), at(x, y)], s);
            }
        }
        Icon::Check => {
            p.line(vec![pos2(r.left() + 0.5, c.y + 0.5), pos2(c.x - 1.5, r.bottom() - 2.0), pos2(r.right(), r.top() + 2.0)], s);
        }
        Icon::Sidebar => {
            p.rect_stroke(r, 2.5, s, egui::StrokeKind::Middle);
            let x = r.left() + r.width() * 0.36;
            p.line_segment([pos2(x, r.top()), pos2(x, r.bottom())], s);
        }
        Icon::Send => {
            p.line_segment([pos2(c.x, r.bottom()), pos2(c.x, r.top())], s);
            p.line(vec![pos2(r.left() + 1.5, c.y - 1.0), pos2(c.x, r.top()), pos2(r.right() - 1.5, c.y - 1.0)], s);
        }
    }
}
