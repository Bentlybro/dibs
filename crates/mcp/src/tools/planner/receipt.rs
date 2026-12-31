//! Tells the person what the planner in the window really did, in dibs' own
//! words. Written after the call, so it never promises something. When it
//! can't be written, that doesn't undo the work.

use dibs_core::{Card, Status, Store};
use serde_json::Value;

pub fn added(store: &Store, project: i64, new: &[Card]) {
    let what = |c: &Card| match (c.status, c.try_out) {
        (Status::Idea, _) => "Added to Ideas",
        (_, true) => "Added for you to try",
        _ => "Added to Todo",
    };
    for head in ["Added to Todo", "Added to Ideas", "Added for you to try"] {
        let cards: Vec<Card> = new.iter().filter(|c| what(c) == head).cloned().collect();
        if !cards.is_empty() {
            let _ = store.receipt(project, head, &cards);
        }
    }
}

/// For everything but new cards.
pub fn changed(store: &Store, project: i64, name: &str, args: &Value) {
    let what = match (name, args["to"].as_str()) {
        ("edit_card", _) => "Changed",
        ("reply_to_card", _) => "Sent your answer to",
        ("move_card", Some("todo")) => "Moved to Todo",
        ("move_card", Some("idea")) => "Moved to Ideas",
        ("move_card", _) => "Archived",
        _ => return,
    };
    if let Ok(card) = store.card(args["id"].as_i64().unwrap_or_default()) {
        let _ = store.receipt(project, what, &[card]);
    }
}

pub fn refused(store: &Store, project: i64, name: &str, args: &Value, why: &anyhow::Error) {
    let what = match name {
        "add_cards" => match args["cards"].as_array().map_or(0, Vec::len) {
            1 => "1 card was not added".into(),
            n => format!("A batch of {n} cards was not added"),
        },
        "edit_card" | "move_card" | "reply_to_card" => format!("Card #{} was not changed", args["id"]),
        _ => return,
    };
    let _ = store.refused(project, &what, &format!("{why:#}"));
}
