use anyhow::ensure;
use dibs_core::Store;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{args, tool};
use crate::render;

#[derive(Deserialize)]
struct Id {
    id: i64,
}

pub fn read_card_def() -> Value {
    tool(
        "read_card",
        "Read one card of this project in full: the task, its result and its story so far.",
        json!({ "id": { "type": "integer" } }),
        &["id"],
    )
}

pub fn read_card(store: &Store, project: i64, a: &Value) -> anyhow::Result<String> {
    let Id { id } = args::parse(a)?;
    let card = store.card(id)?;
    ensure!(card.project_id == project, "Card {id} belongs to another project.");
    Ok(render::full(&card, &store.events(id, 0)?))
}
