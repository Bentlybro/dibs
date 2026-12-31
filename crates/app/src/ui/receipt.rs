//! A receipt in the planner chat: what happened on the board, card by card.

use dibs_core::ChatLine;
use egui::{CursorIcon, Frame, Id, Label, Margin, RichText, Sense, Stroke, Ui};

use super::{
    icons::{self, Icon},
    theme, widgets,
};
use crate::app::Action;

/// More cards than this fold away behind a button.
const SHOWN: usize = 5;

/// "- #12 Fix the door" -> 12 and "Fix the door".
fn card(row: &str) -> Option<(i64, &str)> {
    let (id, title) = row.strip_prefix("- #")?.split_once(' ')?;
    Some((id.parse().ok()?, title))
}

pub fn show(ui: &mut Ui, line: &ChatLine, actions: &mut Vec<Action>) {
    let (head, rest) = line.text.split_once('\n').unwrap_or((&line.text, ""));
    let cards: Vec<_> = rest.lines().filter_map(card).collect();
    let refused = head.ends_with("not added") || head.ends_with("not changed");
    let color = if refused { theme::AMBER } else { theme::GREEN };
    let frame = Frame::new().stroke(Stroke::new(1.0, theme::LINE)).corner_radius(10).inner_margin(Margin::symmetric(12, 9));
    frame.show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.spacing_mut().item_spacing.y = 5.0;
        ui.horizontal(|ui| {
            icons::mark(ui, if refused { Icon::Close } else { Icon::Check }, color);
            ui.label(RichText::new(head).font(theme::bold(14.0)));
            if !cards.is_empty() {
                ui.label(widgets::faint(if cards.len() == 1 { "1 card".into() } else { format!("{} cards", cards.len()) }));
            }
        });
        if cards.is_empty() {
            ui.add(Label::new(widgets::faint(rest)).wrap());
            return;
        }
        let key = Id::unique(("receipt", line.id));
        let mut all = ui.data(|d| d.get_temp(key).unwrap_or(false));
        let n = if all { cards.len() } else { cards.len().min(SHOWN) };
        for (id, title) in &cards[..n] {
            let text = RichText::new(format!("#{id}  {title}")).size(13.5).color(theme::TEXT.gamma_multiply(0.85));
            let r = ui.add(Label::new(text).truncate().selectable(false).sense(Sense::click()));
            if r.on_hover_cursor(CursorIcon::PointingHand).clicked() {
                actions.push(Action::Select(Some(*id)));
            }
        }
        if cards.len() > SHOWN {
            let words = if all { "Show less".into() } else { format!("Show all {}", cards.len()) };
            if ui.small_button(words).clicked() {
                all = !all;
                ui.data_mut(|d| d.insert_temp(key, all));
            }
        }
    });
}

#[cfg(test)]
mod tests {
    #[test]
    fn reads_card_rows() {
        assert_eq!(super::card("- #12 Fix the door"), Some((12, "Fix the door")));
        assert_eq!(super::card("The planner was told why"), None);
    }
}
