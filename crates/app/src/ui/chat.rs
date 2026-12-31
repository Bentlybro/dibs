//! The planner chat, beside the board.

use dibs_core::{ChatLine, Speaker, time};
use egui::{Align, CornerRadius, Frame, Layout, Margin, RichText, ScrollArea, Stroke, TextStyle, Ui};

use super::{
    draft,
    icons::{self, Icon},
    markdown, receipt, theme, widgets,
};
use crate::app::{Action, BoardData};

pub fn show(ui: &mut Ui, data: &BoardData, actions: &mut Vec<Action>) {
    if data.chat.is_empty() && data.planner().is_none() {
        return;
    }
    egui::Panel::right("side")
        .default_size(theme::SIDE)
        .size_range(340.0..=900.0)
        .show_separator_line(false)
        .frame(Frame::new().fill(theme::COLUMN).corner_radius(CornerRadius { nw: 14, sw: 14, ne: 0, se: 0 }).inner_margin(Margin::same(18)))
        .show(ui, |ui| {
            header(ui, data, actions);
            ScrollArea::vertical().id_salt("chat").auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 14.0;
                for line in &data.chat {
                    ui.push_id(line.id, |ui| message(ui, line, actions));
                }
            });
        });
}

fn header(ui: &mut Ui, data: &BoardData, actions: &mut Vec<Action>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new("Planner").font(theme::bold(17.0)));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 2.0;
            if icons::button(ui, Icon::Close, "Hide the chat").clicked() {
                actions.push(Action::ShowChat(false));
            }
            if data.planner().is_none()
                && icons::button(ui, Icon::Plus, "New chat").on_hover_text("Starts over with an empty memory. Your cards stay.").clicked()
            {
                actions.push(Action::NewChat);
            }
        });
    });
}

fn message(ui: &mut Ui, line: &ChatLine, actions: &mut Vec<Action>) {
    // The planner's words sit on the page. Yours, and trouble, get a bubble.
    let (fill, edge) = match line.who {
        Speaker::Planner => {
            let r = ui.scope(|ui| {
                markdown::show(ui, &line.text);
                draft::viewable(ui, &line.images, actions);
            });
            r.response.on_hover_text(time::ago(line.ts));
            return;
        }
        Speaker::Board => return receipt::show(ui, line, actions),
        Speaker::You => (theme::TILE_HOVER, theme::TILE_HOVER),
        Speaker::Problem => (theme::RED.gamma_multiply(0.1), theme::RED.gamma_multiply(0.35)),
    };
    let side = if line.who == Speaker::You { Align::Max } else { Align::Min };
    // As wide as its longest line, up to most of the chat.
    let font = TextStyle::Body.resolve(ui.style());
    let longest = ui.painter().layout_no_wrap(line.text.clone(), font, theme::TEXT).size().x * 1.1 + 24.0;
    let width = longest.max(draft::row_width(ui, line.images.len())).min(ui.available_width() * 0.88);
    ui.with_layout(Layout::top_down(side), |ui| {
        let bubble = Frame::new().fill(fill).stroke(Stroke::new(1.0, edge)).corner_radius(12).inner_margin(Margin::symmetric(12, 8));
        bubble
            .show(ui, |ui| {
                ui.set_max_width(width);
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    markdown::show(ui, &line.text);
                    draft::viewable(ui, &line.images, actions);
                });
            })
            .response
            .on_hover_text(time::ago(line.ts));
        if !line.sent {
            ui.label(widgets::faint("Waiting for the planner"));
        }
    });
}
