//! The bar for doing something with several cards at once.

use dibs_core::Status;
use egui::{Align2, Area, Frame, Id, Margin, Order, Rect, RichText, Stroke, Ui, vec2};

use super::{theme, widgets};
use crate::app::{Action, BoardData};

/// Floats over the bottom of the `board`, so nothing jumps when it appears.
pub fn show(ui: &Ui, data: &BoardData, board: Rect, actions: &mut Vec<Action>) {
    if data.marked.is_empty() {
        return;
    }
    let has = |s: Status| data.cards.iter().any(|c| c.status == s && data.marked.contains(&c.id));
    let area = Area::new(Id::unique("picked")).order(Order::Foreground).pivot(Align2::CENTER_BOTTOM);
    area.fixed_pos(board.center_bottom() - vec2(0.0, 10.0)).show(ui.ctx(), |ui| {
        let frame = Frame::new().fill(theme::TILE_HOVER).stroke(Stroke::new(1.0, theme::BLUE.gamma_multiply(0.6)));
        frame.corner_radius(12).inner_margin(Margin::symmetric(14, 9)).show(ui, |ui| {
            // Keeps the words level with the buttons.
            ui.spacing_mut().interact_size.y = 32.0;
            ui.horizontal(|ui| {
                ui.label(RichText::new(format!("{} picked", data.marked.len())).font(theme::bold(14.5)));
                if has(Status::Idea) && widgets::primary(ui, "Move to Todo", theme::BLUE).clicked() {
                    actions.push(Action::MoveMarked(Status::Todo));
                }
                if has(Status::Todo) && ui.button("Back to Ideas").clicked() {
                    actions.push(Action::MoveMarked(Status::Idea));
                }
                if ui.button("Archive").on_hover_text("Takes them off the board.").clicked() {
                    actions.push(Action::MoveMarked(Status::Archived));
                }
                if ui.button("Clear").on_hover_text("Esc does it too.").clicked() {
                    actions.push(Action::ClearMarks);
                }
            });
        });
    });
}

#[cfg(test)]
mod tests {
    use dibs_core::{NewCard, Store};
    use egui::Modifiers;
    use egui_kittest::{Harness, kittest::Queryable};

    use super::*;

    struct State {
        store: Store,
        data: BoardData,
        fonts: bool,
    }

    /// A board with five ideas, wired up as in the app.
    fn window<'a>(name: &str) -> Harness<'a, State> {
        let dir = std::env::temp_dir().join(format!("dibs-picked-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(&dir.join("board.db")).unwrap();
        let p = store.add_project(&dir).unwrap();
        for n in ["one", "two", "three", "four", "five"] {
            store.add_card(p.id, &NewCard::from_thought(n), "you").unwrap();
        }
        let mut data = BoardData::new(&store);
        data.refresh(&store).unwrap();
        let state = State { store, data, fonts: false };
        let mut h = Harness::builder().with_size(vec2(1300.0, 700.0)).build_ui_state(
            |ui, s: &mut State| {
                if !std::mem::replace(&mut s.fonts, true) {
                    crate::ui::fonts::install(ui.ctx());
                    return ui.ctx().request_repaint();
                }
                let mut actions = Vec::new();
                crate::ui::board::show(ui, &s.data, &mut actions);
                for a in actions {
                    match a {
                        Action::Mark { card, range } => s.data.mark(card, range),
                        Action::MoveMarked(to) => s.data.move_marked(&s.store, to).unwrap(),
                        Action::ClearMarks => s.data.marked.clear(),
                        _ => panic!("a click with a key held must only pick"),
                    }
                    s.data.stale();
                    s.data.refresh(&s.store).unwrap();
                }
            },
            state,
        );
        h.run();
        h
    }

    fn pick(h: &mut Harness<State>, card: &str, key: Modifiers) {
        h.get_by_label(card).click_modifiers(key);
        h.run();
    }

    fn ids(h: &Harness<State>, s: Status) -> Vec<i64> {
        h.state().data.in_column(s).iter().map(|c| c.id).collect()
    }

    #[test]
    fn ctrl_picks_single_cards_and_moves_them() {
        let mut h = window("ctrl");
        for card in ["Card 1: one", "Card 2: two", "Card 4: four", "Card 2: two"] {
            pick(&mut h, card, Modifiers::COMMAND);
        }
        h.get_by_label("2 picked");
        h.get_by_label("Move to Todo").click();
        h.run();
        assert_eq!((ids(&h, Status::Idea), ids(&h, Status::Todo)), (vec![2, 3, 5], vec![1, 4]));
        assert!(h.state().data.marked.is_empty() && h.query_by_label("Archive").is_none());
    }

    #[test]
    fn shift_picks_everything_between_and_archives() {
        let mut h = window("shift");
        pick(&mut h, "Card 2: two", Modifiers::COMMAND);
        pick(&mut h, "Card 4: four", Modifiers::SHIFT);
        h.get_by_label("Archive").click();
        h.run();
        assert_eq!(ids(&h, Status::Idea), [1, 5]);
    }
}
