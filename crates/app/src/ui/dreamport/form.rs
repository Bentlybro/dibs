//! The second page: everything is filled in already, change what is wrong.

use std::path::Path;

use egui::{Align, Frame, Label, Layout, Margin, RichText, TextEdit, Ui};

use super::{
    Ask, DreamportDraft, Page,
    icons::{self, Icon},
    session, theme, widgets,
};
use crate::app::Action;

pub fn show(ui: &mut Ui, d: &mut DreamportDraft, actions: &mut Vec<Action>) {
    let existing = d.existing();
    ui.label(RichText::new(if existing { "Bring in a Dreamport" } else { "New Dreamport" }).font(theme::bold(20.0)));
    ui.add_space(10.0);

    let name = heading(ui, "Name");
    ui.add(TextEdit::singleline(&mut d.name).desired_width(f32::INFINITY).margin(egui::vec2(10.0, 8.0))).labelled_by(name.id);

    heading(ui, "The game");
    let back = place(ui, d.game.as_deref(), "", "Pick another", "Pick the game");

    heading(ui, "The project");
    let what = match &d.folder {
        Some(_) if existing => "You already have this one. Nothing in it is replaced.",
        Some(_) => "A new folder. The first worker sets up Unity and the SDK in it.",
        None => "Pick the folder your worlds are in, or an existing project.",
    };
    if place(ui, d.folder.as_deref(), what, "Change", "Pick a folder") {
        actions.push(Action::Dreamport(Ask::Folder));
    }

    if existing && !d.sessions.is_empty() {
        let name = heading(ui, "Carry on with this Claude session");
        session::show(ui, d, name.id);
    }

    heading(ui, "Your own docs");
    let what = if d.docs.is_some() { "" } else { "Optional. Somnium's official guide is always used." };
    if place(ui, d.docs.as_deref(), what, "Change", "Pick a folder") {
        actions.push(Action::Dreamport(Ask::Docs));
    }

    heading(ui, "Older chats");
    let near = d.older.near();
    let text = match (d.older.picked.len(), near) {
        (0, 0) => widgets::faint("From Codex, or from Claude in your docs folder. None look like this project."),
        (0, 1) => widgets::faint("1 looks like it is about this project."),
        (0, n) => widgets::faint(format!("{n} look like they are about this project.")),
        (1, _) => RichText::new("1 for the planner to read"),
        (n, _) => RichText::new(format!("{n} for the planner to read")),
    };
    ui.horizontal(|ui| {
        if ui.button("Pick older chats").clicked() {
            d.page = Page::Chats;
        }
        ui.label(text);
    });

    let extra = heading(ui, "Anything special about this one?");
    let hint = "Optional. For example: start with the first level, co-op matters most.";
    ui.add(TextEdit::multiline(&mut d.extra).hint_text(hint).desired_rows(2).desired_width(f32::INFINITY).margin(egui::vec2(10.0, 8.0)))
        .labelled_by(extra.id);

    ui.add_space(14.0);
    let ready = d.ready().is_some();
    ui.horizontal(|ui| {
        if icons::labeled(ui, Icon::Send, if existing { "Bring it in" } else { "Plan this Dreamport" }, Some(theme::BLUE), ready).clicked() {
            actions.push(Action::Dreamport(Ask::Start));
        }
        if ui.button("Cancel").clicked() {
            actions.push(Action::Dreamport(Ask::Close));
        }
    });
    let next = if existing {
        "The planner looks at what is there and files cards for what is left. Workers wait until you press Start."
    } else {
        "The planner reads the guides and looks through the game, then files the cards. Workers wait until you press Start."
    };
    ui.label(widgets::faint(next));
    if back {
        d.search.clear();
        d.page = Page::Games;
    }
}

fn heading(ui: &mut Ui, text: &str) -> egui::Response {
    ui.add_space(8.0);
    ui.label(RichText::new(text).font(theme::bold(14.5)))
}

/// A folder, with a button to pick another. True when that is pressed.
fn place(ui: &mut Ui, path: Option<&Path>, what: &str, change: &str, pick: &str) -> bool {
    let mut pressed = false;
    Frame::new().fill(theme::TILE).corner_radius(10).inner_margin(Margin::symmetric(12, 7)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                pressed = ui.button(if path.is_some() { change } else { pick }).clicked();
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    let text = match path {
                        Some(p) => RichText::new(p.to_string_lossy()),
                        None if what.starts_with("Optional") => RichText::new("None"),
                        None => RichText::new("Not picked yet").color(theme::AMBER),
                    };
                    ui.add(Label::new(text).truncate());
                    if !what.is_empty() {
                        ui.add(Label::new(widgets::faint(what)).truncate());
                    }
                });
            });
        });
    });
    pressed
}
