//! The whole board for dibs on another PC, whose window draws it like its own.

use std::sync::Mutex;

use axum::{
    Extension,
    extract::{Query, State as At},
    response::Response,
};
use dibs_core::{
    host,
    snapshot::{Mirror, Open, Snapshot},
};
use serde::Deserialize;

use super::{App, Key, Problem, wait};
use crate::{address, auth, board, state::State};

#[derive(Deserialize)]
pub struct Ask {
    #[serde(default)]
    have: String,
    #[serde(default)]
    wait: u64,
    project: Option<i64>,
    card: Option<i64>,
    #[serde(default)]
    after: i64,
}

pub async fn look(At(state): App, Extension(key): Extension<Key>, Query(ask): Query<Ask>) -> Result<Response, Problem> {
    let open = Open { project: ask.project, card: ask.card, after: ask.after };
    // Waiting looks again and again, so skip the work while nothing moved.
    let last: Mutex<Option<(board::Key, Mirror)>> = Mutex::new(None);
    wait::for_news(&state, &key, wait::Ask { have: ask.have, wait: ask.wait }, || {
        let mut last = last.lock().unwrap_or_else(|e| e.into_inner());
        let now = state.boards.key(&state.store(), &state.runner);
        let planners = state.runner.planners().into_iter().collect();
        let mirror = match last.take() {
            Some((k, m)) if k == now && m.planners == planners => m,
            _ => read(&state, open)?,
        };
        *last = Some((now, mirror.clone()));
        Ok((mirror.rev.clone(), mirror))
    })
    .await
}

fn read(state: &State, open: Open) -> anyhow::Result<Mirror> {
    let mut live: Vec<i64> = state.runner.live().into_iter().collect();
    live.sort_unstable();
    let mut mirror = Mirror {
        rev: String::new(),
        pc: host::name(),
        addresses: address::all(),
        board: Snapshot::read(&state.store(), open)?,
        live,
        planners: state.runner.planners().into_iter().collect(),
    };
    mirror.rev = auth::rev(&mirror)?;
    Ok(mirror)
}
