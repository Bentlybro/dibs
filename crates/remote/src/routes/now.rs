//! What everyone is doing this second. It changes all the time, so it isn't
//! part of the board, and the phone only asks while you're looking.

use std::collections::BTreeMap;

use axum::{
    Extension,
    extract::{Query, State as At},
    response::Response,
};
use serde::Serialize;

use super::{App, Key, Problem, wait};
use crate::{auth, state::State};

#[derive(Serialize)]
struct Now {
    cards: BTreeMap<i64, String>,
    planners: BTreeMap<i64, String>,
}

#[derive(Serialize)]
struct Look {
    rev: String,
    #[serde(flatten)]
    now: Now,
}

pub async fn look(At(state): App, Extension(key): Extension<Key>, Query(ask): Query<wait::Ask>) -> Result<Response, Problem> {
    wait::for_news(&state, &key, ask, || {
        let now = now(&state)?;
        let rev = auth::rev(&now)?;
        Ok((rev.clone(), Look { rev, now }))
    })
    .await
}

fn now(state: &State) -> anyhow::Result<Now> {
    let live = state.runner.live();
    let store = state.store();
    let mut cards = BTreeMap::new();
    for p in store.projects()? {
        cards.extend(store.latest_steps(p.id)?.into_iter().filter(|(id, _)| live.contains(id)));
    }
    Ok(Now { cards, planners: state.runner.planners().into_iter().map(|(id, p)| (id, p.doing)).collect() })
}
