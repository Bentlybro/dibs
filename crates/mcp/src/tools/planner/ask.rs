//! Questions for the person, shown under Needs you with buttons. Only the
//! planner in the window has these: it gets the answers in its chat.

use dibs_core::Store;
use serde::Deserialize;
use serde_json::{Value, json};

use super::super::{args, tool};

#[derive(Deserialize)]
struct Ask {
    question: String,
    #[serde(default)]
    choices: Vec<String>,
}

#[derive(Deserialize)]
struct Close {
    id: i64,
}

pub fn list() -> Vec<Value> {
    vec![
        tool(
            "ask_person",
            "Ask the person one decision. It waits under Needs you with a button for each choice, and their answer comes to you as their next message. Don't wait for it.",
            json!({
                "question": { "type": "string", "description": "One short, plain question that makes sense without this chat." },
                "choices": { "type": "array", "maxItems": 4, "items": { "type": "string" }, "description": "Two to four answers of a few words, the one you assumed first. Leave out when only their own words will do. They can always write something else." }
            }),
            &["question"],
        ),
        tool(
            "close_question",
            "Take away a question the person already answered in the chat, or that no longer matters. list_cards shows the open ones.",
            json!({ "id": { "type": "integer" } }),
            &["id"],
        ),
    ]
}

/// `None` when the tool is not one of these.
pub fn call(store: &Store, project: i64, name: &str, a: &Value) -> Option<anyhow::Result<String>> {
    matches!(name, "ask_person" | "close_question").then(|| {
        if name == "ask_person" {
            let Ask { question, choices } = args::parse(a)?;
            let id = store.ask(project, &question, &choices)?;
            Ok(format!("Question {id} is under Needs you. The person sees it there, so don't repeat it in your reply."))
        } else {
            let Close { id } = args::parse(a)?;
            store.close_question(id, project)?;
            Ok("Closed.".into())
        }
    })
}
