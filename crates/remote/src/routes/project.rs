//! What you only need when you open it: settings, older chat, earlier chats.

use std::path::Path as File;

use axum::{
    Json,
    extract::{Path, State as At},
};
use dibs_core::{
    claude::{EFFORTS, MODELS},
    git, sessions,
};
use serde::Serialize;
use serde_json::{Value, json};

use super::{App, Problem, folders, slow::slowly};
use crate::{
    board::{self, LineLook},
    earlier,
};

pub async fn settings(At(state): App, Path(id): Path<i64>) -> Result<Json<Value>, Problem> {
    let (p, pause_at) = {
        let store = state.store();
        (store.project(id)?, store.pause_at())
    };
    let options = |list: &[(&str, &str)]| list.iter().map(|(key, name)| json!({ "key": key, "name": name })).collect::<Vec<_>>();
    Ok(Json(json!({
        "auto_accept": p.auto_accept,
        "mode": p.mode.key(),
        "can_copy": git::can_use_worktrees(File::new(&p.path)),
        "workers": p.max_workers,
        "model": p.model,
        "effort": p.effort,
        "notes": p.notes,
        "branch": p.base_branch,
        "docs": p.docs,
        "game": p.game,
        "pause_at": pause_at,
        "models": options(MODELS),
        "efforts": options(EFFORTS),
    })))
}

/// As far back as the window shows.
pub async fn chat(At(state): App, Path(id): Path<i64>) -> Result<Json<Vec<LineLook>>, Problem> {
    Ok(Json(state.store().chat(id)?.into_iter().map(board::line).collect()))
}

#[derive(Serialize)]
pub struct Earlier {
    /// Claude sessions in this folder, which the planner can carry on.
    claude: Vec<Session>,
    /// Chats it can only read.
    others: Vec<Other>,
    /// Why some could not be listed.
    problem: Option<String>,
}

#[derive(Serialize)]
struct Session {
    id: String,
    title: String,
    last_used: i64,
}

#[derive(Serialize)]
struct Other {
    id: String,
    title: String,
    source: &'static str,
    place: String,
    last_used: i64,
    near: bool,
}

pub async fn earlier(At(state): App, Path(id): Path<i64>) -> Result<Json<Earlier>, Problem> {
    let p = state.store().project(id)?;
    slowly(move || {
        let (others, problem) = earlier::all(&p);
        let claude = sessions::saved(File::new(&p.path)).into_iter();
        Ok(Earlier {
            claude: claude.map(|s| Session { id: s.id, title: s.title, last_used: s.last_used }).collect(),
            others: others
                .into_iter()
                .map(|c| Other { source: c.source.name(), place: folders::name(&c.folder), id: c.id, title: c.title, last_used: c.last_used, near: c.near })
                .collect(),
            problem,
        })
    })
    .await
}
