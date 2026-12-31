//! What the card asks for.

use std::path::Path;

use dibs_core::Card;
use egui::{CollapsingHeader, Label, RichText, ScrollArea, Ui};

use super::{draft, markdown, theme, widgets};
use crate::app::Action;

pub fn show(ui: &mut Ui, c: &Card, actions: &mut Vec<Action>) {
    ScrollArea::vertical().id_salt(("task", c.id)).auto_shrink([false, false]).show(ui, |ui| {
        draft::viewable(ui, &c.images, actions);
        if c.body.is_empty() && c.done_when.is_empty() {
            ui.label(widgets::faint("Only a title so far."));
        }
        markdown::show(ui, &c.body);
        if !c.done_when.is_empty() {
            heading(ui, if c.try_out { "What to look at" } else { "Done when" });
            markdown::show(ui, &c.done_when);
        }
        if !c.uses.is_empty() {
            heading(ui, "Needs open");
            ui.label(c.uses.join(", "));
        }
        if !c.guides.is_empty() {
            heading(ui, "Docs to read");
            for g in &c.guides {
                let name = Path::new(g).file_name().unwrap_or(g.as_ref()).to_string_lossy();
                ui.label(name).on_hover_text(g);
            }
        }
        ui.add_space(8.0);
        if let Some(said) = c.own_words() {
            CollapsingHeader::new("What you said").id_salt(("said", c.id)).default_open(c.is_rough()).show(ui, |ui| {
                ui.add(Label::new(said).wrap());
            });
        }
        if !c.background.is_empty() {
            CollapsingHeader::new("Background").id_salt(("background", c.id)).show(ui, |ui| markdown::show(ui, &c.background));
        }
    });
}

fn heading(ui: &mut Ui, words: &str) {
    ui.add_space(8.0);
    ui.label(RichText::new(words).font(theme::bold(13.5)).color(theme::FAINT));
}
