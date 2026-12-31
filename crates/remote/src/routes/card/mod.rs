//! One card in full.

pub mod changes;
pub mod log;

use std::path::Path as File;

use axum::{
    Json,
    extract::{Path, State as At},
};
use dibs_core::{Event, waits_for};
use serde_json::{Value, json};

use super::{App, Problem};
use crate::board::state_of;

/// Everything but the full log and the changes.
pub async fn look(At(state): App, Path(id): Path<i64>) -> Result<Json<Value>, Problem> {
    let store = state.store();
    let c = store.card(id)?;
    let project = store.project(c.project_id)?;
    let live = state.runner.live().contains(&id);
    let story: Vec<Value> = store.events(id, 0)?.iter().filter(|e| e.is_highlight()).map(event).collect();
    let guides: Vec<_> = c.guides.iter().map(|g| File::new(g).file_name().unwrap_or(g.as_ref()).to_string_lossy()).collect();
    Ok(Json(json!({
        "id": c.id,
        "project": c.project_id,
        "title": c.title,
        "status": c.status.key(),
        "state": state_of(&c, &project, live),
        "reason": c.reason.map(|r| r.key()),
        "live": live,
        "running": project.running,
        "updated": c.updated,
        "body": c.body,
        "background": c.background,
        "said": c.own_words().unwrap_or_default(),
        "rough": c.is_rough(),
        "done_when": c.done_when,
        "uses": c.uses,
        "guides": guides,
        "branch": c.branch,
        "after": waits_for(&c, &store.cards(c.project_id)?),
        "summary": c.summary,
        "check_notes": c.check_notes,
        "merge_problem": c.merge_problem,
        "try_out": c.try_out,
        "can_accept": c.can_accept(),
        "has_changes": c.head_commit.is_some(),
        "held": c.held,
        "pictures": c.images.len(),
        "added": c.lines_added,
        "removed": c.lines_removed,
        "story": story,
    })))
}

fn event(e: &Event) -> Value {
    json!({ "id": e.id, "ts": e.ts, "kind": e.kind.key(), "title": e.title, "body": e.body })
}
