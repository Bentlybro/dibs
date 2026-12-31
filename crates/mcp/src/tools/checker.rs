use anyhow::bail;
use dibs_core::{EventKind, Report, Store};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{args, tool};

#[derive(Deserialize)]
struct Notes {
    #[serde(alias = "text")]
    notes: String,
}

pub fn list() -> Vec<Value> {
    let notes = |d: &str| json!({ "notes": { "type": "string", "description": d } });
    vec![
        tool(
            "pass",
            "The card does everything on its 'done when' list. Call once, then stop.",
            notes("What you ran or looked at and what you saw, in a few plain sentences. Say what you could not check."),
            &["notes"],
        ),
        tool(
            "fail",
            "The card does not meet its 'done when' list, or it breaks something. Call once, then stop.",
            notes("Exactly what is wrong and how to see it, so the builder can fix it."),
            &["notes"],
        ),
    ]
}

pub fn call(store: &Store, card: i64, name: &str, a: &Value) -> anyhow::Result<String> {
    let (title, make): (_, fn(String) -> Report) = match name {
        "pass" => ("Check passed", Report::Passed),
        "fail" => ("Check failed", Report::Failed),
        _ => bail!("There is no tool called {name}."),
    };
    let Notes { notes } = args::parse(a)?;
    store.report(card, &make(notes.clone()))?;
    store.log(card, EventKind::Note, "checker", title, &notes)?;
    Ok("Recorded. Stop here.".into())
}
