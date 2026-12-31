use dibs_core::chats::Source;
use egui::Role;
use egui_kittest::{Harness, kittest::Queryable};

use super::*;

#[test]
fn tick_and_search() {
    let chat = |id: &str, title: &str, near: bool| Chat::new(Source::Codex, id, title, "F:/Worlds/Portal", near);
    let list = vec![chat("a", "Fix the lifts", true), chat("b", "Taxes", false)];
    let mut h = Harness::builder().with_size(egui::vec2(600.0, 400.0)).build_ui_state(
        |ui, s: &mut (Older, bool)| {
            if !std::mem::replace(&mut s.1, true) {
                crate::ui::fonts::install(ui.ctx());
                return ui.ctx().request_repaint();
            }
            show(ui, &mut s.0, 250.0);
        },
        (Older::new((list, None)), false),
    );
    h.run();
    assert!(h.query_by_label("Probably about this project").is_some());
    // Both the box and the words beside it, once each.
    h.get_by_role_and_label(Role::CheckBox, "Fix the lifts").click();
    h.run();
    h.get_by_role_and_label(Role::Label, "Taxes").click();
    h.run();
    assert_eq!(h.state().0.chosen().len(), 2);
    h.get_by_role_and_label(Role::Label, "Taxes").click();
    h.run();
    h.state_mut().0.search = "taxes".into();
    h.run();
    assert!(h.query_by_label("Fix the lifts").is_none());
    let ids: Vec<_> = h.state().0.chosen().into_iter().map(|c| c.id).collect();
    assert_eq!(ids, ["a"], "a search doesn't untick anything");
}
