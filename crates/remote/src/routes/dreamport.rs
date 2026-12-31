//! What there is to choose from for a Dreamport, and a form that is filled in
//! already.

use std::path::{Path, PathBuf};

use axum::{
    Json,
    extract::{Query, State as At},
};
use dibs_core::{dreamport, sessions, steam};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{App, Problem, folders, slow::slowly};

type Places = (Option<PathBuf>, Option<PathBuf>);

fn places(state: &crate::state::State) -> anyhow::Result<Places> {
    let store = state.store();
    Ok((store.dreamport_worlds()?, store.dreamport_docs()?))
}

pub async fn choices(At(state): App) -> Result<Json<Value>, Problem> {
    let (worlds, _) = places(&state)?;
    slowly(move || {
        let found = worlds.as_deref().map(dreamport::worlds_in).unwrap_or_default();
        Ok(json!({
            "games": steam::games().iter().map(|g| json!({ "name": g.name, "path": g.path })).collect::<Vec<_>>(),
            "worlds": found.iter().map(|w| json!({ "name": w.name, "path": w.path, "last_used": w.last_used })).collect::<Vec<_>>(),
        }))
    })
    .await
}

#[derive(Deserialize)]
pub struct Ask {
    /// A project you have, or the folder it should go in.
    folder: Option<PathBuf>,
    game: Option<PathBuf>,
}

pub async fn plan(At(state): App, Query(ask): Query<Ask>) -> Result<Json<Value>, Problem> {
    let (worlds, docs) = places(&state)?;
    slowly(move || {
        let games = steam::games();
        let have = ask.folder.clone().filter(|f| dreamport::is_unity(f));
        let picked = ask.game.as_deref().map(|g| steam::game_at(g, &games));
        let (name, game) = match (&have, picked) {
            (Some(f), Some(g)) => (folders::name(f), Some(g.path)),
            (Some(f), None) => (folders::name(f), steam::guess(&folders::name(f), &games).map(|g| g.path.clone())),
            (None, Some(g)) => (g.name, Some(g.path)),
            (None, None) => (String::new(), None),
        };
        let folder = ask.folder.or(worlds).map(|f| dreamport::folder_for(&f, &name));
        let saved = have.as_deref().map(sessions::saved).unwrap_or_default();
        Ok(json!({
            "name": name,
            "game": game,
            "folder": folder,
            "existing": folder.as_deref().is_some_and(dreamport::is_unity),
            "docs": docs.as_deref().map(Path::to_string_lossy),
            "sessions": saved.iter().map(|s| json!({ "id": s.id, "title": s.title, "last_used": s.last_used })).collect::<Vec<_>>(),
        }))
    })
    .await
}
