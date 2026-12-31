//! Extra tools for a Claude session that does cards itself.

use anyhow::ensure;
use dibs_core::Store;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{args, tool};
use crate::render;

#[derive(Deserialize)]
struct Pick {
    id: i64,
    #[serde(default)]
    text: String,
}

pub fn list() -> Vec<Value> {
    let id = json!({ "id": { "type": "integer" } });
    vec![
        tool(
            "take_card",
            "Take a Todo card to do yourself, here in this session. Workers then leave it alone. Returns the full card.",
            id.clone(),
            &["id"],
        ),
        tool(
            "hand_in_card",
            "Hand in a card you took, once it is done and tested. A separate checker looks at it, then the person accepts it.",
            json!({ "id": { "type": "integer" }, "text": { "type": "string", "description": "What changed, how you tested it and what happened, in a few plain sentences." } }),
            &["id", "text"],
        ),
        tool("give_back_card", "Put a card you took back in Todo, for a worker to do.", id, &["id"]),
    ]
}

/// `None` when the tool is not one of these.
pub fn call(store: &Store, project: i64, name: &str, a: &Value) -> Option<anyhow::Result<String>> {
    matches!(name, "take_card" | "hand_in_card" | "give_back_card").then(|| {
        let Pick { id, text } = args::parse(a)?;
        ensure!(store.card(id)?.project_id == project, "Card {id} belongs to another project.");
        match name {
            "take_card" => {
                store.take(id)?;
                Ok(render::full(&store.card(id)?, &store.events(id, 0)?))
            }
            "hand_in_card" => {
                store.hand_in(id, &text)?;
                Ok(format!("Handed in. Card {id} goes to a checker."))
            }
            _ => {
                store.give_back(id)?;
                Ok(format!("Card {id} is back in Todo."))
            }
        }
    })
}
