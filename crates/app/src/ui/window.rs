//! Our own window frame, instead of the bar Windows puts on top: three quiet
//! buttons, dragging by the empty parts, and resizing at the edges.

use egui::{
    Align2, Area, Color32, Context, CursorIcon, Id, LayerId, Order, PointerButton, Pos2, RawInput, Rect, ResizeDirection, Role, Sense, Stroke,
    StrokeKind, Ui, ViewportCommand, WidgetInfo, pos2, vec2,
};

use super::theme;

const BUTTON: f32 = 38.0;
/// Above the top row, which is `ROW` high. The buttons reach up into it, so
/// the very corner of the screen closes a maximized window.
const ABOVE: f32 = 12.0;
const ROW: f32 = 34.0;
/// How much of the top row the buttons need.
pub const ROOM: f32 = 3.0 * BUTTON + 6.0;
/// How close to the edge you can grab it.
const EDGE: f32 = 5.0;

#[derive(Clone, Copy)]
enum Mark {
    Minimize,
    Maximize,
    Close,
}

/// With a shadow, Windows also draws a line in its own colour along the top.
pub fn no_top_line(cc: &eframe::CreationContext) {
    #[cfg(windows)]
    if let Some(w) = cc.winit_window() {
        winit::platform::windows::WindowExtWindows::set_undecorated_shadow(&**w, false);
    }
    #[cfg(not(windows))]
    let _ = cc;
}

fn maximized(ctx: &Context) -> bool {
    ctx.input(|i| i.viewport().maximized.unwrap_or(false))
}

/// Move the window by the empty parts of `area`. Call before adding what is in
/// it, so buttons there still get their clicks.
pub fn handle(ui: &Ui, area: Rect) {
    let r = ui.interact(area, ui.scope_id().with("move window"), Sense::click_and_drag());
    if r.double_clicked() {
        ui.ctx().send_viewport_cmd(ViewportCommand::Maximized(!maximized(ui.ctx())));
    } else if r.drag_started_by(PointerButton::Primary) {
        ui.ctx().send_viewport_cmd(ViewportCommand::StartDrag);
    }
}

/// The buttons and the thin line around the window. Above everything, so you
/// can also close or minimize while a dialog is open.
pub fn show(ctx: &Context) {
    let window = ctx.viewport_rect();
    let big = maximized(ctx);
    let area = Area::new(Id::unique("window buttons")).order(Order::Tooltip).pivot(Align2::RIGHT_TOP).constrain(false);
    area.fixed_pos(window.right_top()).show(ctx, |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        ui.horizontal(|ui| {
            if button(ui, Mark::Minimize, "Minimize", big) {
                ctx.send_viewport_cmd(ViewportCommand::Minimized(true));
            }
            if button(ui, Mark::Maximize, if big { "Restore" } else { "Maximize" }, big) {
                ctx.send_viewport_cmd(ViewportCommand::Maximized(!big));
            }
            if button(ui, Mark::Close, "Close", big) {
                ctx.send_viewport_cmd(ViewportCommand::Close);
            }
        });
    });
    if !big {
        let p = ctx.layer_painter(LayerId::new(Order::Tooltip, Id::unique("window line")));
        p.rect_stroke(window, 0.0, Stroke::new(1.0, theme::LINE), StrokeKind::Inside);
        if let Some(d) = ctx.pointer_latest_pos().and_then(|at| edge(window, at)) {
            ctx.set_cursor_icon(cursor(d));
        }
    }
}

fn button(ui: &mut Ui, mark: Mark, name: &str, big: bool) -> bool {
    let (rect, r) = ui.allocate_exact_size(vec2(BUTTON, ABOVE + ROW), Sense::click());
    r.widget_info(|| WidgetInfo::labeled(Role::Button, true, name));
    let hot = r.hovered() || r.has_focus();
    let back = match mark {
        _ if !hot => Color32::TRANSPARENT,
        Mark::Close => theme::RED.gamma_multiply(0.85),
        _ => theme::TILE_HOVER,
    };
    let rect = rect.with_min_y(rect.top() + ABOVE).shrink(2.0);
    ui.painter().rect_filled(rect, 8.0, back);
    let line = Stroke::new(1.2, if hot { theme::TEXT } else { theme::FAINT });
    let m = Rect::from_center_size(rect.center(), vec2(9.0, 9.0));
    let p = ui.painter();
    match mark {
        Mark::Minimize => drop(p.line_segment([m.left_center(), m.right_center()], line)),
        Mark::Maximize if big => {
            // Two windows, one behind the other.
            let front = Rect::from_min_max(m.min + vec2(0.0, 2.0), m.max - vec2(2.0, 0.0));
            p.rect_stroke(front, 1.0, line, StrokeKind::Middle);
            p.line(vec![pos2(m.left() + 2.5, m.top()), m.right_top(), pos2(m.right(), m.bottom() - 2.5)], line);
        }
        Mark::Maximize => drop(p.rect_stroke(m, 1.0, line, StrokeKind::Middle)),
        Mark::Close => {
            p.line_segment([m.left_top(), m.right_bottom()], line);
            p.line_segment([m.right_top(), m.left_bottom()], line);
        }
    }
    r.clicked()
}

/// Pressing at the edge resizes. The press is taken out here, so nothing that
/// lies under the edge gets it too.
pub fn resize(ctx: &Context, raw: &mut RawInput) {
    if maximized(ctx) {
        return;
    }
    let window = ctx.viewport_rect();
    raw.events.retain(|e| {
        let egui::Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, .. } = e else { return true };
        let Some(d) = edge(window, *pos) else { return true };
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(d));
        false
    });
}

fn edge(window: Rect, at: Pos2) -> Option<ResizeDirection> {
    use ResizeDirection::*;
    if !window.contains(at) {
        return None;
    }
    // Corners are easier to hit than one pixel where two edges meet.
    let near = |distance: f32, reach: f32| distance < reach;
    let (l, r, t, b) = (at.x - window.left(), window.right() - at.x, at.y - window.top(), window.bottom() - at.y);
    let on_edge = [l, r, t, b].into_iter().any(|d| near(d, EDGE));
    let c = EDGE * 2.5;
    match (near(l, c), near(r, c), near(t, c), near(b, c)) {
        _ if !on_edge => None,
        (true, _, true, _) => Some(NorthWest),
        (_, true, true, _) => Some(NorthEast),
        (true, _, _, true) => Some(SouthWest),
        (_, true, _, true) => Some(SouthEast),
        (true, ..) => Some(West),
        (_, true, ..) => Some(East),
        (_, _, true, _) => Some(North),
        _ => Some(South),
    }
}

fn cursor(d: ResizeDirection) -> CursorIcon {
    use ResizeDirection::*;
    match d {
        North | South => CursorIcon::ResizeVertical,
        East | West => CursorIcon::ResizeHorizontal,
        NorthEast | SouthWest => CursorIcon::ResizeNeSw,
        NorthWest | SouthEast => CursorIcon::ResizeNwSe,
    }
}

#[cfg(test)]
mod tests {
    use egui::Event;
    use egui_kittest::{Harness, kittest::Queryable};

    use super::*;

    #[test]
    fn edges_resize_and_the_rest_does_not() {
        let w = Rect::from_min_size(Pos2::ZERO, vec2(1000.0, 600.0));
        let at = |x, y| edge(w, pos2(x, y));
        assert_eq!(at(500.0, 300.0), None);
        assert_eq!(at(500.0, 8.0), None, "the top row still moves the window");
        assert_eq!(at(500.0, 2.0), Some(ResizeDirection::North));
        assert_eq!(at(2.0, 300.0), Some(ResizeDirection::West));
        assert_eq!(at(990.0, 598.0), Some(ResizeDirection::SouthEast));
        assert_eq!(at(998.0, 10.0), Some(ResizeDirection::NorthEast));
        assert_eq!(at(985.0, 15.0), None, "the close button");
    }

    #[test]
    fn the_empty_part_moves_the_window_and_buttons_still_work() {
        let mut fonts = false;
        let mut h = Harness::builder().with_size(vec2(600.0, 300.0)).build_ui_state(
            move |ui, clicks: &mut usize| {
                if !std::mem::replace(&mut fonts, true) {
                    crate::ui::fonts::install(ui.ctx());
                    return ui.ctx().request_repaint();
                }
                handle(ui, Rect::from_min_size(Pos2::ZERO, vec2(600.0, 58.0)));
                *clicks += ui.button("Pause").clicked() as usize;
                show(ui.ctx());
            },
            0,
        );
        h.run();
        h.get_by_label("Pause").click();
        assert!(asked(&mut h).is_empty());
        assert_eq!(*h.state(), 1);
        h.get_by_label("Close").click();
        assert_eq!(asked(&mut h), [ViewportCommand::Close]);

        let press = |at, pressed| Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Default::default() };
        h.event(Event::PointerMoved(pos2(300.0, 30.0)));
        h.event(press(pos2(300.0, 30.0), true));
        h.step();
        h.event(Event::PointerMoved(pos2(340.0, 40.0)));
        assert_eq!(asked(&mut h), [ViewportCommand::StartDrag]);
    }

    /// Run a few frames and collect what the window was told to do.
    fn asked(h: &mut Harness<usize>) -> Vec<ViewportCommand> {
        let mut all = Vec::new();
        for _ in 0..4 {
            h.step();
            all.extend(h.output().viewport_output.values().flat_map(|v| v.commands.clone()));
        }
        all
    }
}
