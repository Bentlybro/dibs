//! Everything the agents did on a card. What went in and out of each step can
//! be long, so that is asked for step by step.

use axum::{
    Json,
    extract::{Path, Query, State as At},
};
use dibs_core::{
    Event, EventKind,
    steps::{self, Row},
};
use serde::{Deserialize, Serialize};

use crate::routes::{App, Problem};

/// More than this is only sent when you ask for the earlier part.
const LATEST: usize = 200;
/// Tool output can be huge. This much is worth reading on a phone.
const MOST: usize = 6000;

#[derive(Deserialize)]
pub struct Ask {
    #[serde(default)]
    all: bool,
}

#[derive(Serialize)]
pub struct Log {
    /// How many earlier lines there are.
    earlier: usize,
    lines: Vec<Line>,
}

#[derive(Serialize)]
struct Line {
    id: i64,
    ts: i64,
    /// "step" for something an agent did, else the kind of event.
    kind: &'static str,
    title: String,
    /// What a step was about, or the words of anything else.
    text: String,
    failed: bool,
}

pub async fn look(At(state): App, Path(id): Path<i64>, Query(ask): Query<Ask>) -> Result<Json<Log>, Problem> {
    let events = state.store().events(id, 0)?;
    let rows = steps::rows(&events);
    let earlier = if ask.all { 0 } else { rows.len().saturating_sub(LATEST) };
    Ok(Json(Log { earlier, lines: rows[earlier..].iter().map(line).collect() }))
}

fn line(row: &Row) -> Line {
    let (e, result) = match row {
        Row::Did { call, result } => (*call, *result),
        Row::Said(e) => (*e, None),
    };
    let base = Line { id: e.id, ts: e.ts, kind: e.kind.key(), title: e.title.clone(), text: clip(&e.body), failed: false };
    if let Row::Did { .. } = row {
        let step = steps::plain(&e.title);
        let failed = result.is_some_and(|r| r.kind == EventKind::Error);
        Line { kind: "step", title: step.what, text: step.about, failed, ..base }
    } else if steps::result_of(e.kind, &e.title).is_some() {
        let first = e.body.trim().lines().next().unwrap_or("Nothing").chars().take(200).collect();
        Line { kind: "step", title: "Result".into(), text: first, failed: e.kind == EventKind::Error, ..base }
    } else {
        base
    }
}

#[derive(Serialize)]
pub struct Step {
    went_in: String,
    /// `None` while it is still busy.
    came_out: Option<String>,
}

pub async fn step(At(state): App, Path((card, id)): Path<(i64, i64)>) -> Result<Json<Step>, Problem> {
    let events = state.store().events(card, 0)?;
    let found = steps::rows(&events).into_iter().find_map(|row| match row {
        Row::Did { call, result } if call.id == id => Some(Step { went_in: clip(&call.body), came_out: result.map(out) }),
        Row::Said(e) if e.id == id => Some(Step { went_in: String::new(), came_out: Some(out(e)) }),
        _ => None,
    });
    Ok(Json(found.ok_or_else(|| anyhow::anyhow!("That step is gone."))?))
}

fn out(e: &Event) -> String {
    clip(&e.body)
}

fn clip(text: &str) -> String {
    match text.char_indices().nth(MOST) {
        Some((at, _)) => format!("{}\n\nThere is more than fits here.", &text[..at]),
        None => text.into(),
    }
}
