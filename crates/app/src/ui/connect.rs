//! Other PCs with dibs on them: connect to one, or forget it.

use egui::{Align, Context, Layout, RichText, TextEdit, Ui};

use super::{far, theme, widgets};
use crate::app::{Action, Connect, Machine};

const WIDTH: f32 = 520.0;

pub fn show(ctx: &Context, c: &mut Connect, machines: &[Machine], actions: &mut Vec<Action>) {
    let modal = widgets::dialog("connect").show(ctx, |ui| {
        ui.set_width(WIDTH);
        ui.label(RichText::new("Other PCs").font(theme::bold(20.0)));
        ui.label(widgets::faint("See and use the board of dibs on another PC, right here."));
        ui.add_space(8.0);
        for (i, m) in machines.iter().enumerate() {
            row(ui, m, i, actions);
        }
        for step in ["1. On the other PC, open dibs and press Phone.", "2. Pick On, then press Copy it for another PC.", "3. Paste it here."] {
            ui.label(RichText::new(step).font(theme::bold(14.5)));
        }
        ui.add_space(4.0);
        let trying = c.is_trying();
        let field = TextEdit::singleline(&mut c.code).hint_text("dibs://pair").desired_width(f32::INFINITY).margin(egui::Margin::symmetric(10, 8));
        let r = ui.add_enabled(!trying, field);
        let entered = r.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        if let Some(why) = &c.problem {
            ui.label(RichText::new(why).color(theme::RED));
        }
        ui.add_space(4.0);
        ui.horizontal(|ui| {
            let ready = !trying && !c.code.trim().is_empty();
            ui.add_enabled_ui(ready, |ui| {
                let text = if trying { "Connecting" } else { "Connect" };
                if widgets::primary(ui, text, theme::BLUE).clicked() || (entered && ready) {
                    actions.push(Action::Connect);
                }
            });
            if ui.button("Close").clicked() {
                actions.push(Action::CloseConnect);
            }
        });
    });
    if modal.should_close() {
        actions.push(Action::CloseConnect);
    }
}

fn row(ui: &mut Ui, m: &Machine, i: usize, actions: &mut Vec<Action>) {
    ui.horizontal(|ui| {
        widgets::dot(ui, far::color(m));
        ui.label(RichText::new(&m.pc.name).font(theme::bold(14.5)));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.button("Forget").on_hover_text("Takes it off this list. Nothing on that PC changes.").clicked() {
                actions.push(Action::ForgetPc(i));
            }
        });
    });
    ui.add_space(4.0);
}
