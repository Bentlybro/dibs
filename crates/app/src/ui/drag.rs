//! The card in your hand while you drag it.

use dibs_core::Card;
use egui::{Color32, Id, LayerId, Order, Rect, Response, Stroke, StrokeKind, Ui, Vec2, epaint::Shadow, pos2, vec2};

use super::{glide, theme};

/// The card being dragged.
pub struct Dragged(pub i64);

/// Call for a card that can be dragged. `count` is how many come along.
pub fn follow(ui: &Ui, card: &Card, tile: &Response, count: usize) {
    let key = Id::unique(("grab", card.id));
    let ctx = ui.ctx();
    let Some(pointer) = ctx.pointer_latest_pos() else { return };
    if tile.drag_started() {
        // Hold it by the spot you grabbed, also if the mouse moved a bit since.
        let origin = ctx.input(|i| i.pointer.press_origin()).unwrap_or(pointer);
        ctx.data_mut(|d| d.insert_temp(key, tile.rect.min - origin));
    }
    let Some(grab) = ctx.data(|d| d.get_temp::<Vec2>(key)) else { return };
    let held = Rect::from_min_size(pointer + grab, tile.rect.size());
    if tile.dragged() {
        tile.dnd_set_drag_payload(Dragged(card.id));
        ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
        paint(ui, card, held, count);
    } else if tile.drag_stopped() {
        ctx.data_mut(|d| d.remove::<Vec2>(key));
        glide::let_go(ui, card, held);
    }
}

fn paint(ui: &Ui, card: &Card, at: Rect, count: usize) {
    let p = ui.ctx().layer_painter(LayerId::new(Order::Tooltip, Id::unique("held")));
    let shadow = Shadow { offset: [0, 10], blur: 28, spread: 2, color: Color32::from_black_alpha(170) };
    if count > 1 {
        // The others peek out behind it.
        p.rect(at.translate(vec2(6.0, 6.0)), 10.0, theme::TILE, Stroke::new(1.0, theme::LINE), StrokeKind::Inside);
    }
    p.add(shadow.as_shape(at, 10.0));
    p.rect(at, 10.0, theme::PICKED, Stroke::new(1.5, theme::BLUE), StrokeKind::Inside);
    let words = p.layout(card.title.clone(), theme::bold(14.5), theme::TEXT, at.width() - 26.0);
    p.with_clip_rect(at.shrink(4.0)).galley(at.min + vec2(13.0, 10.0), words, theme::TEXT);
    if count > 1 {
        let number = p.layout_no_wrap(count.to_string(), theme::bold(13.0), theme::ON_COLOR);
        let spot = pos2(at.right() - 4.0, at.top() + 4.0);
        p.circle_filled(spot, 12.0, theme::BLUE);
        p.galley(spot - number.size() / 2.0, number, theme::ON_COLOR);
    }
}

/// Light up a column you can drop on, more so when you are over it.
pub fn target(ui: &Ui, column: &Response) {
    if !egui::DragAndDrop::has_payload_of_type::<Dragged>(ui.ctx()) {
        return;
    }
    let over = column.dnd_hover_payload::<Dragged>().is_some();
    let strength = ui.ctx().animate_bool(column.id.with("drop"), over);
    let area = column.rect.expand(6.0);
    let p = ui.painter().with_clip_rect(area.expand(2.0));
    p.rect(
        area,
        12.0,
        theme::BLUE.gamma_multiply(0.02 + 0.07 * strength),
        Stroke::new(1.5, theme::BLUE.gamma_multiply(0.25 + 0.6 * strength)),
        StrokeKind::Inside,
    );
}

#[cfg(test)]
mod tests {
    use dibs_core::{Status, Store, NewCard};
    use egui::{Event, Modifiers, PointerButton, Pos2};
    use egui_kittest::{Harness, kittest::Queryable};

    use super::*;
    use crate::{app::{Action, BoardData}, ui::board};

    struct State {
        data: BoardData,
        /// The card, or none for all picked ones, and where it went.
        moved: Vec<(Option<i64>, Status)>,
        fonts: bool,
    }

    fn button(at: Pos2, pressed: bool) -> Event {
        Event::PointerButton { pos: at, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE }
    }

    #[test]
    fn a_card_dropped_on_todo_moves_there() {
        assert_eq!(drop_on_todo("one", &[]), [(Some(1), Status::Todo)]);
    }

    #[test]
    fn a_picked_card_brings_the_others() {
        assert_eq!(drop_on_todo("group", &[1, 2]), [(None, Status::Todo)]);
        assert_eq!(drop_on_todo("other", &[2, 3]), [(Some(1), Status::Todo)], "this one wasn't picked");
    }

    /// Drag card 1 to Todo with these cards picked.
    fn drop_on_todo(name: &str, picked: &[i64]) -> Vec<(Option<i64>, Status)> {
        let dir = std::env::temp_dir().join(format!("dibs-drag-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(&dir.join("board.db")).unwrap();
        let p = store.add_project(&dir).unwrap();
        for n in ["one", "two", "three"] {
            store.add_card(p.id, &NewCard::from_thought(n), "you").unwrap();
        }
        let mut data = BoardData::new(&store);
        data.refresh(&store).unwrap();
        data.marked.extend(picked);
        let mut h = Harness::builder().with_size(vec2(1300.0, 700.0)).build_ui_state(
            |ui, s: &mut State| {
                if !std::mem::replace(&mut s.fonts, true) {
                    crate::ui::fonts::install(ui.ctx());
                    return ui.ctx().request_repaint();
                }
                let mut actions = Vec::new();
                board::show(ui, &s.data, &mut actions);
                s.moved.extend(actions.into_iter().filter_map(|a| match a {
                    Action::Move(id, to) => Some((Some(id), to)),
                    Action::MoveMarked(to) => Some((None, to)),
                    _ => None,
                }));
            },
            State { data, moved: Vec::new(), fonts: false },
        );
        h.run();
        let from = h.get_by_label("Card 1: one").rect().center();
        // Todo is empty, so it is folded. That strip takes cards too.
        let to = h.get_by_label("Todo, 0, folded").rect().center();
        h.event(Event::PointerMoved(from));
        h.event(button(from, true));
        h.step();
        for t in [0.2, 0.6, 1.0] {
            h.event(Event::PointerMoved(from.lerp(to, t)));
            h.step();
        }
        assert!(egui::DragAndDrop::has_payload_of_type::<Dragged>(&h.ctx));
        h.event(button(to, false));
        h.run();
        h.state().moved.clone()
    }
}
