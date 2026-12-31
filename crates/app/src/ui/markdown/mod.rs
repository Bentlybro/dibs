//! Draws the Markdown agents write.

mod blocks;
mod inline;
mod table;

use egui::{Frame, Label, Margin, RichText, Stroke, TextStyle, Ui, vec2};

use self::blocks::Block;
use super::theme;

pub fn show(ui: &mut Ui, text: &str) {
    let size = TextStyle::Body.resolve(ui.style()).size;
    ui.scope(|ui| {
        ui.spacing_mut().item_spacing.y = 4.0;
        for (i, b) in blocks::parse(text).iter().enumerate() {
            ui.push_id(i, |ui| block(ui, b, size));
        }
    });
}

fn block(ui: &mut Ui, b: &Block, size: f32) {
    match b {
        Block::Heading(words) => {
            ui.add_space(3.0);
            ui.add(Label::new(inline::job(words, size + 1.5, theme::TEXT, true)).wrap());
        }
        Block::Text(words) => {
            ui.add(Label::new(inline::job(words, size, theme::TEXT, false)).wrap());
        }
        Block::Item { depth, mark, text } => {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing.x = 7.0;
                ui.add_space(4.0 + 16.0 * (*depth).min(5) as f32);
                ui.add(Label::new(RichText::new(mark).size(size).color(theme::FAINT)).extend());
                // Its own column, so a second line starts under the first.
                ui.vertical(|ui| ui.add(Label::new(inline::job(text, size, theme::TEXT, false)).wrap()));
            });
        }
        Block::Code(code) => {
            Frame::new().fill(theme::FIELD).stroke(Stroke::new(1.0, theme::LINE)).corner_radius(8).inner_margin(Margin::symmetric(10, 7)).show(ui, |ui| {
                ui.add(Label::new(RichText::new(code).monospace()).wrap());
            });
        }
        Block::Table(rows) => table::show(ui, rows, size),
        Block::Quote(words) => {
            let r = Frame::new().inner_margin(Margin { left: 12, ..Default::default() }).show(ui, |ui| {
                ui.add(Label::new(inline::job(words, size, theme::FAINT, false)).wrap());
            });
            let edge = r.response.rect;
            ui.painter().vline(edge.left() + 3.0, edge.y_range(), Stroke::new(2.5, theme::LINE));
        }
        Block::Rule => {
            ui.separator();
        }
        Block::Gap => {
            ui.allocate_space(vec2(1.0, 3.0));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::show;

    /// The test window panics on a letter it has no font for.
    #[test]
    fn draws_whatever_an_agent_writes() {
        let text = "## Done \u{2705}\n- **\u{26a0}\u{fe0f} watch** \u{2192} `a \u{2502} b`\n\u{1f680} \u{2714} \u{2026} \u{2014} \u{2611}\n| a | *b* |\n|--|--|\n| c |\n1. x\n> y\n```\nz";
        let mut fonts = false;
        let mut h = egui_kittest::Harness::new_ui(move |ui| {
            if !std::mem::replace(&mut fonts, true) {
                crate::ui::fonts::install(ui.ctx());
                return ui.ctx().request_repaint();
            }
            show(ui, text);
        });
        h.run();
    }

    /// Wider than its space would push the panel around it off the window.
    #[test]
    fn stays_inside_its_space() {
        let long = "word ".repeat(60) + &"x".repeat(300);
        let text = format!("{long}\n- {long}\n> {long}\n```\n{long}\n```\n| {long} | {long} |\n|-|-|\n| a | {long} |");
        let mut fonts = false;
        let mut h = egui_kittest::Harness::builder().with_size(egui::vec2(420.0, 4000.0)).build_ui(move |ui| {
            if !std::mem::replace(&mut fonts, true) {
                crate::ui::fonts::install(ui.ctx());
                return ui.ctx().request_repaint();
            }
            let room = ui.available_width();
            let used = ui.scope(|ui| show(ui, &text)).response.rect.width();
            assert!(used <= room + 1.0, "{used} is wider than {room}");
        });
        h.run();
    }
}
