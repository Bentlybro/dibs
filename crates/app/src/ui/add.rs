//! Add projects: the folders you already use Claude Code in, one click each.

use dibs_core::{Project, sessions::UsedFolder, time};
use egui::{Align, Context, Frame, Label, Layout, Margin, RichText, ScrollArea, Ui};

use super::{
    icons::{self, Icon},
    theme, widgets,
};
use crate::app::Action;

pub fn show(ctx: &Context, folders: &[UsedFolder], projects: &[Project], actions: &mut Vec<Action>) {
    let modal = widgets::dialog("add").show(ctx, |ui| {
        ui.set_width(640.0);
        ui.label(RichText::new("Add your projects").font(theme::bold(20.0)));
        ui.label(widgets::faint("Folders you've used Claude Code in, newest first. Workers start only when you say so."));
        if folders.is_empty() {
            ui.label("None found. Pick a folder yourself.");
        }
        ScrollArea::vertical().max_height(400.0).auto_shrink([false, true]).show(ui, |ui| {
            for f in folders {
                let added = projects.iter().any(|p| f.path.as_os_str() == p.path.as_str());
                row(ui, f, added, actions);
            }
        });
        ui.horizontal(|ui| {
            if widgets::primary(ui, "Done", theme::BLUE).clicked() {
                actions.push(Action::CloseAddProject);
            }
            if ui.button("Pick another folder").clicked() {
                actions.push(Action::AddFolder);
            }
        });
    });
    if modal.should_close() {
        actions.push(Action::CloseAddProject);
    }
}

fn row(ui: &mut Ui, f: &UsedFolder, added: bool, actions: &mut Vec<Action>) {
    let name = f.path.file_name().unwrap_or(f.path.as_os_str()).to_string_lossy();
    Frame::new().fill(theme::TILE).corner_radius(10).inner_margin(Margin::symmetric(12, 7)).show(ui, |ui| {
        ui.horizontal(|ui| {
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if added {
                    widgets::tag(ui, "Added", theme::GREEN);
                } else if icons::labeled(ui, Icon::Plus, "Add", Some(theme::BLUE), true).clicked() {
                    actions.push(Action::AddThis(f.path.clone()));
                }
                ui.label(widgets::faint(time::ago(f.last_used)));
                ui.with_layout(Layout::top_down(Align::Min), |ui| {
                    ui.spacing_mut().item_spacing.y = 1.0;
                    ui.add(Label::new(RichText::new(name).font(theme::bold(14.5))).truncate());
                    ui.add(Label::new(widgets::faint(f.path.to_string_lossy())).truncate());
                });
            });
        });
    });
}
