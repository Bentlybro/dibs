use anyhow::bail;
use dibs_core::{EventKind, NewCard, Report, Store};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{args, similar, tool};

#[derive(Deserialize)]
struct Text {
    text: String,
}

#[derive(Deserialize)]
struct HandIn {
    text: String,
    #[serde(default)]
    title: String,
}

#[derive(Deserialize)]
struct Idea {
    title: String,
    #[serde(default)]
    body: String,
    #[serde(default)]
    anyway: bool,
}

pub fn list() -> Vec<Value> {
    let text = |d: &str| json!({ "text": { "type": "string", "description": d } });
    vec![
        tool(
            "progress",
            "Put a one-line progress note on your card, so the person watching the board knows where you are.",
            text("One short, plain sentence."),
            &["text"],
        ),
        tool(
            "finish",
            "Hand the card in. Call this once, when the work is complete, tested and committed, then stop.",
            json!({
                "text": { "type": "string", "description": "Two to five plain sentences: what changed, how you tested it and what happened, and anything the person should know." },
                "title": { "type": "string", "description": "A new title for the card. Only when the person changed what it is about, so the old title is wrong." }
            }),
            &["text"],
        ),
        tool(
            "ask",
            "Ask the person a question you cannot answer yourself, then stop. You are resumed with their answer.",
            text("The question, with enough context to answer it without reading the code, and your suggested answer."),
            &["text"],
        ),
        tool(
            "add_idea",
            "File something you noticed that is outside your card, such as another bug. Do not work on it.",
            json!({
                "title": { "type": "string" },
                "body": { "type": "string" },
                "anyway": { "type": "boolean", "description": "File it even though a card like it exists, because yours is different." }
            }),
            &["title"],
        ),
    ]
}

pub fn call(store: &Store, card: i64, name: &str, a: &Value) -> anyhow::Result<String> {
    match name {
        "progress" => {
            let Text { text } = args::parse(a)?;
            store.log(card, EventKind::Note, "worker", &text, "")?;
            Ok("Noted.".into())
        }
        "finish" => {
            let HandIn { text, title } = args::parse(a)?;
            store.report(card, &Report::Finished(text.clone()))?;
            if !title.trim().is_empty() {
                store.retitle(card, &title)?;
            }
            store.log(card, EventKind::Note, "worker", "Handed in", &text)?;
            Ok("Handed in. Stop here.".into())
        }
        "ask" => {
            let Text { text } = args::parse(a)?;
            store.report(card, &Report::Question(text.clone()))?;
            store.log(card, EventKind::Note, "worker", "Asked a question", &text)?;
            Ok("Asked. Stop here; you will be resumed with the answer.".into())
        }
        "add_idea" => {
            let Idea { title, body, anyway } = args::parse(a)?;
            let project = store.card(card)?.project_id;
            if !anyway && let Some(c) = similar::find(&title, &store.cards(project)?) {
                return Ok(format!("Not filed: card #{} \"{}\" looks like the same thing. If yours is different, call again with anyway: true.", c.id, c.title));
            }
            let new = NewCard { title, body: format!("{body}\n\nNoticed while working on card #{card}."), ..Default::default() };
            Ok(format!("Filed as idea #{}. Carry on with your card.", store.add_card(project, &new, "worker")?.id))
        }
        _ => bail!("There is no tool called {name}."),
    }
}
