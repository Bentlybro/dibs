//! Turn the phone link on, and pair a phone by scanning a code.

use dibs_core::{Phone, time};
use egui::{Align, Color32, Context, Layout, Mesh, Rect, RichText, Sense, Ui, vec2};
use qrcode::{Color, QrCode};

use super::{choice, theme, widgets};
use crate::app::Action;

const WIDTH: f32 = 560.0;
const CODE: f32 = 270.0;

/// What the dialog shows about the link.
pub enum Link<'a> {
    Off,
    /// The text to scan.
    Pairing(&'a str),
    /// The code was used just now.
    Paired,
}

pub fn show(ctx: &Context, link: Link, phones: &[Phone], actions: &mut Vec<Action>) {
    let modal = widgets::dialog("phone").show(ctx, |ui| {
        ui.set_width(WIDTH);
        ui.label(RichText::new("Your phone").font(theme::bold(20.0)));
        ui.label(widgets::faint("See the board, throw in ideas and answer cards from the dibs app."));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let off = matches!(link, Link::Off);
            let w = (WIDTH - 10.0) / 2.0;
            if choice::tile(ui, w, off, "Off", "Nothing can connect to this PC.").clicked() && !off {
                actions.push(Action::PhoneLink(false));
            }
            if choice::tile(ui, w, !off, "On", "Only phones and PCs you pair can connect.").clicked() && off {
                actions.push(Action::PhoneLink(true));
            }
        });
        ui.add_space(8.0);
        match link {
            Link::Off => {}
            Link::Pairing(text) => pairing(ui, text),
            Link::Paired => {
                ui.label(RichText::new("Paired. Have a look at your phone.").font(theme::bold(16.0)).color(theme::GREEN));
                if ui.button("Pair another phone").clicked() {
                    actions.push(Action::OpenPhone);
                }
            }
        }
        for p in phones {
            row(ui, p, actions);
        }
        ui.add_space(4.0);
        if widgets::primary(ui, "Done", theme::BLUE).clicked() {
            actions.push(Action::ClosePhone);
        }
    });
    if modal.should_close() {
        actions.push(Action::ClosePhone);
    }
}

fn pairing(ui: &mut Ui, text: &str) {
    ui.horizontal(|ui| {
        code(ui, text);
        ui.add_space(12.0);
        ui.vertical(|ui| {
            ui.add_space(24.0);
            let first = if cfg!(windows) { "1. If Windows asks, press Allow." } else { "1. Let port 8757 through your firewall." };
            for step in [first, "2. Open dibs on your phone.", "3. Press Scan the code."] {
                ui.label(RichText::new(step).font(theme::bold(15.0)));
            }
            ui.add_space(6.0);
            ui.label(widgets::faint("Have both on the same Wi-Fi, or on Tailscale.\nThe code works for one phone."));
            ui.add_space(12.0);
            let tip = "Then open Other PCs in dibs over there, and paste it.";
            if ui.button("Copy it for another PC").on_hover_text(tip).clicked() {
                ui.ctx().copy_text(text.into());
            }
        });
    });
}

/// Dark squares on white, with the empty edge scanners need. Every square is a
/// whole number of pixels, so none of them blur.
fn code(ui: &mut Ui, text: &str) {
    let Ok(code) = QrCode::with_error_correction_level(text, qrcode::EcLevel::L) else { return };
    let n = code.width();
    let scale = ui.ctx().pixels_per_point();
    let square = (CODE * scale / (n + 8) as f32).ceil() / scale;
    let (rect, _) = ui.allocate_exact_size(vec2(1.0, 1.0) * square * (n + 8) as f32, Sense::hover());
    ui.painter().rect_filled(rect, 10.0, Color32::WHITE);
    let corner = (rect.min.to_vec2() * scale).round() / scale;
    let mut dark = Mesh::default();
    for (i, _) in code.to_colors().iter().enumerate().filter(|(_, c)| **c == Color::Dark) {
        let at = corner + vec2((i % n + 4) as f32, (i / n + 4) as f32) * square;
        dark.add_colored_rect(Rect::from_min_size(at.to_pos2(), vec2(square, square)), Color32::BLACK);
    }
    ui.painter().add(dark);
}

fn row(ui: &mut Ui, p: &Phone, actions: &mut Vec<Action>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(&p.name).font(theme::bold(14.5)));
        ui.label(widgets::faint(format!("last here {}", time::ago(p.last_seen))));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button("Forget").on_hover_text("It can't connect any more until you pair it again.").clicked() {
                actions.push(Action::ForgetPhone(p.id));
            }
        });
    });
}
