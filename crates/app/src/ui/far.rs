//! How another PC is doing, in a colour and a few words.

use dibs_link::State;
use egui::{Color32, RichText, Ui, vec2};

use super::{theme, widgets};
use crate::app::Machine;

pub fn color(m: &Machine) -> Color32 {
    match m.state() {
        State::Online => theme::GREEN,
        State::Connecting => theme::FAINT,
        State::Offline(_) | State::Forgotten => theme::AMBER,
    }
}

pub fn words(m: &Machine) -> String {
    match m.state() {
        State::Online => "Connected".into(),
        State::Connecting => "Connecting".into(),
        State::Offline(why) => format!("Not connected. {why}"),
        State::Forgotten => "It no longer lets this PC in. Connect to it again under Other PCs.".into(),
    }
}

/// Which PC you are looking at, beside the title.
pub fn badge(ui: &mut Ui, m: &Machine) {
    let fresh = matches!(m.state(), State::Online);
    let text = if fresh { m.pc.name.clone() } else { format!("{}, not connected", m.pc.name) };
    ui.scope(|ui| widgets::tag(ui, &text, color(m))).response.on_hover_text(words(m));
}

/// Instead of a board, while there is none to show.
pub fn nothing(ui: &mut Ui, m: &Machine) {
    egui::CentralPanel::default().frame(egui::Frame::new().fill(theme::BG)).show(ui, |ui| {
        ui.allocate_space(vec2(0.0, ui.available_height() * 0.35));
        ui.vertical_centered(|ui| {
            ui.label(RichText::new(&m.pc.name).font(theme::bold(20.0)));
            let text = if m.state() == State::Online { "No projects there yet. Add one in dibs on that PC.".into() } else { words(m) };
            ui.label(widgets::faint(text));
        });
    });
}
