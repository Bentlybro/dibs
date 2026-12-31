//! Which Claude session a project you bring in carries on with.

use dibs_core::time;
use egui::{ComboBox, Ui};

use super::{DreamportDraft, widgets};

const FRESH: &str = "None, start fresh";

pub fn show(ui: &mut Ui, d: &mut DreamportDraft, name: egui::Id) {
    let DreamportDraft { sessions, session, .. } = d;
    let label = |id: &Option<String>| match sessions.iter().find(|s| Some(&s.id) == id.as_ref()) {
        Some(s) => format!("{} ({})", s.title, time::ago(s.last_used)),
        None => FRESH.into(),
    };
    let width = ui.available_width();
    let r = ComboBox::from_id_salt("session").selected_text(label(session)).width(width).truncate().height(260.0).show_ui(ui, |ui| {
        ui.set_max_width(width);
        for s in sessions.iter() {
            let id = Some(s.id.clone());
            let text = label(&id);
            ui.selectable_value(session, id, text);
        }
        ui.selectable_value(session, None, FRESH);
    });
    r.response.labelled_by(name);
    let what = if session.is_some() {
        "It becomes the planner here and remembers that chat. It works on a copy, so the original stays as it was."
    } else {
        "A new planner looks at the project with fresh eyes."
    };
    ui.label(widgets::faint(what));
}
