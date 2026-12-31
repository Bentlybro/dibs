use anyhow::{Context, bail, ensure};
use dibs_core::{CardEdit, NewCard, Status, Store};
use serde::Deserialize;
use serde_json::Value;

use super::{
    super::{
        args,
        said::{self, Quotes},
    },
    receipt,
};
use crate::render;

#[derive(Deserialize)]
struct Cards {
    cards: Vec<CardArgs>,
}

#[derive(Deserialize)]
struct CardArgs {
    title: String,
    body: String,
    #[serde(default)]
    background: String,
    said: Option<Vec<String>>,
    #[serde(default)]
    guides: Vec<String>,
    #[serde(default)]
    done_when: String,
    priority: Option<i64>,
    #[serde(default)]
    uses: Vec<String>,
    #[serde(default)]
    depends_on: Vec<i64>,
    #[serde(default)]
    images: Vec<String>,
    #[serde(default)]
    try_out: bool,
    #[serde(default)]
    after: Vec<usize>,
    ready: bool,
}

#[derive(Deserialize)]
struct EditArgs {
    id: i64,
    title: Option<String>,
    body: Option<String>,
    background: Option<String>,
    done_when: Option<String>,
    priority: Option<i64>,
    uses: Option<Vec<String>>,
    depends_on: Option<Vec<i64>>,
    images: Option<Vec<String>>,
    guides: Option<Vec<String>>,
    try_out: Option<bool>,
}

#[derive(Deserialize)]
struct Move {
    id: i64,
    to: String,
}

#[derive(Deserialize)]
struct Reply {
    id: i64,
    text: String,
}

pub fn call(store: &Store, project: i64, name: &str, a: &Value, quotes: Quotes) -> anyhow::Result<String> {
    let result = run(store, project, name, a, quotes);
    // Only the planner in the window has a chat to put receipts in.
    if quotes == Quotes::Checked {
        match &result {
            Ok(_) => receipt::changed(store, project, name, a),
            Err(e) => receipt::refused(store, project, name, a, e),
        }
    }
    result
}

fn run(store: &Store, project: i64, name: &str, a: &Value, quotes: Quotes) -> anyhow::Result<String> {
    let mine = |id: i64| -> anyhow::Result<()> {
        ensure!(store.card(id)?.project_id == project, "Card {id} belongs to another project.");
        Ok(())
    };
    match name {
        "add_cards" => add(store, project, args::parse(a)?, quotes),
        "list_cards" => {
            let p = store.project(project)?;
            let state = if p.running { "Workers are on." } else { "Workers are paused; the person starts them in the dibs window." };
            Ok(format!("{}\n{state}\n\n{}{}", p.name, render::board(&store.cards(project)?), render::questions(&store.questions(project)?)))
        }
        "edit_card" => {
            let e: EditArgs = args::parse(a)?;
            mine(e.id)?;
            pictures_exist(e.images.as_deref().unwrap_or_default())?;
            guides_exist(e.guides.as_deref().unwrap_or_default())?;
            if let Some(text) = &e.background {
                let card = store.card(e.id)?;
                has_background(card.status == Status::Todo && !e.try_out.unwrap_or(card.try_out), text, e.id)?;
            }
            let edit = CardEdit {
                title: e.title,
                body: e.body,
                background: e.background,
                done_when: e.done_when,
                priority: e.priority,
                uses: e.uses,
                depends_on: e.depends_on,
                images: e.images,
                guides: e.guides,
                try_out: e.try_out,
            };
            Ok(format!("Changed {}", render::line(&store.edit_card(e.id, &edit)?)))
        }
        "move_card" => {
            let m: Move = args::parse(a)?;
            mine(m.id)?;
            let to = Status::parse(&m.to).context("move to todo, idea or archived")?;
            let card = store.card(m.id)?;
            has_background(to == Status::Todo && !card.try_out, &card.background, m.id)?;
            store.move_unstarted(m.id, to, "planner")?;
            Ok(format!("Card {} is in {}.", m.id, to.label()))
        }
        "reply_to_card" => {
            let r: Reply = args::parse(a)?;
            mine(r.id)?;
            ensure!(!store.card(r.id)?.try_out, "Card {} is for the person to try, so it has no worker. File what they ran into as new cards.", r.id);
            store.reply(r.id, &r.text)?;
            Ok(format!("Sent. Card {} goes back to its worker.", r.id))
        }
        _ => bail!("There is no tool called {name}."),
    }
}

fn add(store: &Store, project: i64, Cards { cards }: Cards, quotes: Quotes) -> anyhow::Result<String> {
    let mut new = Vec::new();
    for (i, c) in cards.into_iter().enumerate() {
        ensure!(c.after.iter().all(|&n| n < i), "Card {i} ({}): 'after' counts from 0 and can only name cards before it in this call. None of this call was added; cards from earlier calls are safe.", c.title);
        ensure!(!c.ready || !c.done_when.trim().is_empty(), "Card {i}: a card in Todo needs 'done_when' so it can be checked.");
        has_background(c.ready && !c.try_out, &c.background, i)?;
        pictures_exist(&c.images)?;
        guides_exist(&c.guides)?;
        let card = NewCard {
            title: c.title,
            said: said::words(store, project, c.said, quotes)?,
            guides: c.guides,
            body: c.body,
            background: c.background,
            done_when: c.done_when,
            priority: c.priority,
            uses: c.uses,
            depends_on: c.depends_on,
            images: c.images,
            try_out: c.try_out,
            ready: c.ready,
        };
        new.push((card, c.after));
    }
    let made = store.add_cards(project, &new, "planner")?;
    if quotes == Quotes::Checked {
        receipt::added(store, project, &made);
    }
    Ok(format!("Added:\n{}", made.iter().map(render::line).collect::<Vec<_>>().join("\n")))
}

fn pictures_exist(paths: &[String]) -> anyhow::Result<()> {
    match paths.iter().find(|p| !std::path::Path::new(p).is_file()) {
        Some(p) => bail!("There is no picture at {p}. Use the full path you were given."),
        None => Ok(()),
    }
}

/// A worker never sees the chat, so nothing goes to Todo without this.
fn has_background(todo: bool, text: &str, card: impl std::fmt::Display) -> anyhow::Result<()> {
    ensure!(
        !todo || !text.trim().is_empty(),
        "Card {card}: a card in Todo needs 'background', because its worker never sees this chat. Nothing was changed. \
Set it with add_cards or edit_card. If those have no such field, load them again with ToolSearch (select:mcp__dibs__add_cards,mcp__dibs__edit_card)."
    );
    Ok(())
}

fn guides_exist(paths: &[String]) -> anyhow::Result<()> {
    let ok = |p: &&String| std::path::Path::new(p).is_absolute() && std::path::Path::new(p).is_file();
    match paths.iter().find(|p| !ok(p)) {
        Some(p) => bail!("There is no doc at {p}. Give the full path of a file."),
        None => Ok(()),
    }
}
