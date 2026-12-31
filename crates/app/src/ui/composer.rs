//! The box along the bottom. Whatever you type goes to the planner, or straight
//! to Ideas.

use dibs_core::{snapshot::Planning, time};
use egui::{Align, ComboBox, Frame, Key, KeyboardShortcut, Label, Layout, Margin, Modifiers, RichText, ScrollArea, Stroke, TextEdit, TextStyle, Ui};

use super::{
    draft::{self, Draft},
    icons::{self, Icon},
    theme, widgets,
};
use crate::app::{Action, BoardData, Target};

/// It grows with what you write up to here, then scrolls.
const MAX_HEIGHT: f32 = 260.0;
const OUTER: Margin = Margin { left: 16, right: 16, top: 4, bottom: 14 };
const INNER: Margin = Margin { left: 14, right: 10, top: 10, bottom: 8 };
/// The row under the text: hint and buttons, plus the gap and the border.
const FOOTER: f32 = 34.0 + 8.0 + 2.0;

/// What the box sits under.
#[derive(Clone, Copy)]
pub enum Place<'a> {
    Board { data: &'a BoardData, chat_open: bool },
    /// Every project at once, so it also says who it is for.
    All(&'a BoardData),
}

enum Pressed {
    Nothing,
    Enter,
    CtrlEnter,
}

pub fn show(ui: &mut Ui, draft: &mut Draft, place: Place, actions: &mut Vec<Action>) {
    // Work out the height first, so the box is right in the same frame you type.
    let height = text_height(ui, &draft.text).min(MAX_HEIGHT);
    let pictures = if draft.images.is_empty() { 0.0 } else { draft::THUMB + 8.0 };
    egui::Panel::bottom("composer")
        .exact_size(height + pictures + FOOTER + INNER.sum().y + OUTER.sum().y)
        .show_separator_line(false)
        .frame(Frame::new().fill(theme::BG).inner_margin(OUTER))
        .show(ui, |ui| {
            Frame::new()
                .fill(theme::FIELD)
                .stroke(Stroke::new(1.0, theme::LINE))
                .corner_radius(14)
                .inner_margin(INNER)
                .show(ui, |ui| {
                    if !draft.images.is_empty() {
                        ScrollArea::horizontal().id_salt("pictures").max_height(draft::THUMB).show(ui, |ui| {
                            draft::removable(ui, &mut draft.images);
                        });
                    }
                    let pressed = editor(ui, &mut draft.text, height);
                    footer(ui, draft, place, pressed, actions);
                });
        });
}

fn footer(ui: &mut Ui, draft: &Draft, place: Place, pressed: Pressed, actions: &mut Vec<Action>) {
    let ready = !draft.is_empty();
    ui.horizontal(|ui| {
        if icons::button(ui, Icon::Picture, "Add pictures. You can also paste or drop them.").clicked() {
            actions.push(Action::PickPictures(Target::Box));
        }
        match place {
            Place::Board { data, chat_open } => {
                if icons::button(ui, Icon::Chat, if chat_open { "Hide the chat" } else { "Show the chat" }).clicked() {
                    actions.push(Action::ShowChat(!chat_open));
                }
                if let Some(p) = data.planner() {
                    planner(ui, p, actions);
                }
            }
            Place::All(data) => aim(ui, data, actions),
        }
        // Only while it is of use.
        if ready {
            ui.add(Label::new(widgets::faint("Enter sends, Shift+Enter for a new line")).truncate());
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let send = icons::labeled(ui, Icon::Send, "Send to planner", Some(theme::BLUE), ready).clicked();
            let save = icons::labeled(ui, Icon::Plus, "Save idea", None, ready).on_hover_text("Straight to Ideas, without the planner. Ctrl+Enter does it too.").clicked();
            match pressed {
                _ if !ready => {}
                _ if send => actions.push(Action::Send),
                _ if save => actions.push(Action::SaveIdea),
                Pressed::Enter => actions.push(Action::Send),
                Pressed::CtrlEnter => actions.push(Action::SaveIdea),
                Pressed::Nothing => {}
            }
        });
    });
}

/// What the planner is doing, always in view while it is busy.
fn planner(ui: &mut Ui, p: &Planning, actions: &mut Vec<Action>) {
    widgets::pulse(ui, theme::VIOLET);
    let words: String = p.doing.chars().take(60).collect();
    ui.label(RichText::new(format!("Planner: {words}")).color(theme::VIOLET));
    ui.label(widgets::faint(time::since(p.since)));
    if ui.small_button("Stop").on_hover_text("Stop the planner").clicked() {
        actions.push(Action::StopPlanner);
    }
}

fn aim(ui: &mut Ui, data: &BoardData, actions: &mut Vec<Action>) {
    let Some(at) = data.project() else { return };
    ComboBox::from_id_salt("aim").selected_text(format!("For {}", at.name)).width(170.0).show_ui(ui, |ui| {
        for p in &data.projects {
            if ui.selectable_label(p.id == at.id, &p.name).clicked() {
                actions.push(Action::Aim(p.id));
            }
        }
    });
}

/// How tall the text is once wrapped, and never less than one line.
fn text_height(ui: &Ui, text: &str) -> f32 {
    let width = ui.available_width() - OUTER.sum().x - INNER.sum().x - 2.0;
    let font = TextStyle::Body.resolve(ui.style());
    let line = ui.text_style_height(&TextStyle::Body);
    ui.painter().layout(text.into(), font, theme::TEXT, width).size().y.max(line) + 2.0
}

fn editor(ui: &mut Ui, text: &mut String, height: f32) -> Pressed {
    ScrollArea::vertical()
        .id_salt("composer")
        .max_height(height)
        .min_scrolled_height(height)
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let r = ui.add(
                TextEdit::multiline(text)
                    .hint_text("What's on your mind?")
                    .desired_rows(1)
                    .desired_width(f32::INFINITY)
                    .frame(Frame::NONE)
                    .margin(Margin::ZERO)
                    .return_key(KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter)),
            );
            let (enter, held) = ui.input(|i| (i.key_pressed(Key::Enter), i.modifiers));
            match (r.has_focus() && enter, held.is_none(), held.command_only()) {
                (true, true, _) => Pressed::Enter,
                (true, _, true) => Pressed::CtrlEnter,
                _ => Pressed::Nothing,
            }
        })
        .inner
}

#[cfg(test)]
mod tests {
    use egui::{Key, Modifiers, accesskit::Role, vec2};
    use egui_kittest::{Harness, kittest::Queryable};

    use super::*;

    #[derive(Default)]
    struct State {
        draft: Draft,
        sent: Vec<String>,
        saved: Vec<String>,
        fonts: bool,
    }

    fn window<'a>() -> Harness<'a, State> {
        let mut h = Harness::builder().with_size(vec2(900.0, 600.0)).build_ui_state(
            |ui, s: &mut State| {
                // Fonts count from the frame after they are installed.
                if !std::mem::replace(&mut s.fonts, true) {
                    crate::ui::fonts::install(ui.ctx());
                    return ui.ctx().request_repaint();
                }
                let mut actions = Vec::new();
                show(ui, &mut s.draft, Place::Board { data: &BoardData::default(), chat_open: true }, &mut actions);
                for a in actions {
                    match a {
                        Action::Send => s.sent.push(std::mem::take(&mut s.draft.text)),
                        Action::SaveIdea => s.saved.push(std::mem::take(&mut s.draft.text)),
                        _ => {}
                    }
                }
            },
            State::default(),
        );
        h.run();
        h
    }

    fn write(h: &mut Harness<State>, text: &str) {
        h.get_by_role(Role::MultilineTextInput).type_text(text);
        h.run();
    }

    #[test]
    fn enter_sends_shift_enter_breaks_ctrl_enter_saves() {
        let mut h = window();
        h.get_by_role(Role::MultilineTextInput).focus();
        h.run();
        write(&mut h, "one");
        h.key_press_modifiers(Modifiers::SHIFT, Key::Enter);
        h.run();
        write(&mut h, "two");
        assert_eq!(h.state().draft.text, "one\ntwo");
        h.key_press(Key::Enter);
        h.run();
        assert_eq!(h.state().sent, ["one\ntwo"]);

        // An empty box sends nothing.
        h.key_press(Key::Enter);
        h.run();
        assert_eq!(h.state().sent.len(), 1);

        write(&mut h, "later");
        h.key_press_modifiers(Modifiers::COMMAND, Key::Enter);
        h.run();
        assert_eq!(h.state().saved, ["later"]);
        assert_eq!(h.state().sent.len(), 1);
    }

    #[test]
    fn long_text_wraps_and_the_box_grows() {
        let height = |h: &Harness<State>| h.get_by_role(Role::MultilineTextInput).rect().height();
        let mut h = window();
        let one_line = height(&h);
        h.state_mut().draft.text = "a long thought that keeps going ".repeat(15);
        h.run();
        assert!(height(&h) > one_line * 2.5, "{} is not much taller than {one_line}", height(&h));
        assert!(h.get_by_role(Role::MultilineTextInput).rect().width() < 900.0);

        // A huge one scrolls instead of taking over the window, also with pictures.
        h.state_mut().draft.text = "a long thought that keeps going ".repeat(300);
        h.state_mut().draft.images = vec!["C:/none.png".into()];
        h.run();
        let send = h.get_by_label("Send to planner").rect();
        assert!(send.bottom() <= 600.0, "the button is off the window: {send:?}");
    }
}
