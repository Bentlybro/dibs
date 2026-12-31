use axum::{
    Extension,
    extract::{Query, State as At},
    response::Response,
};

use super::{App, Key, Problem, wait};

pub async fn look(At(state): App, Extension(key): Extension<Key>, Query(ask): Query<wait::Ask>) -> Result<Response, Problem> {
    wait::for_news(&state, &key, ask, || {
        let look = state.boards.look(&state.store(), &state.runner)?;
        Ok((look.rev.clone(), look))
    })
    .await
}
