mod act;
mod board;
mod card;
mod dreamport;
mod folders;
mod mirror;
mod now;
mod pair;
mod phone_app;
mod picture;
mod project;
mod slow;
mod wait;

use std::{sync::Arc, time::Duration};

use axum::{
    Json, Router,
    body::to_bytes,
    extract::{DefaultBodyLimit, Request, State as At},
    http::{StatusCode, header::AUTHORIZATION},
    middleware::{self, Next},
    response::{IntoResponse, Response},
    routing::{get, post},
};
use serde_json::json;
use tower_http::compression::CompressionLayer;

use crate::{auth, state::State};

type App = At<Arc<State>>;

const BIGGEST_PICTURE: usize = 20 * 1024 * 1024;
const MOST_FROM_STRANGERS: usize = 64 * 1024;

pub fn all(state: Arc<State>) -> Router {
    // Words shrink to a fraction, which counts when you're not at home.
    let words = Router::new()
        .route("/board", get(board::look))
        .route("/now", get(now::look))
        .route("/mirror", get(mirror::look))
        .route("/card/{id}", get(card::look))
        .route("/card/{id}/log", get(card::log::look))
        .route("/card/{id}/log/{step}", get(card::log::step))
        .route("/card/{id}/changes", get(card::changes::look))
        .route("/project/{id}/settings", get(project::settings))
        .route("/project/{id}/chat", get(project::chat))
        .route("/project/{id}/earlier", get(project::earlier))
        .route("/folders", get(folders::look))
        .route("/used-folders", get(folders::used))
        .route("/dreamport/choices", get(dreamport::choices))
        .route("/dreamport/plan", get(dreamport::plan))
        .route("/act", post(act::act))
        .layer(CompressionLayer::new());
    let files = Router::new()
        .route("/card/{id}/picture/{n}", get(picture::of_card))
        .route("/project/{id}/line/{line}/picture/{n}", get(picture::of_line))
        .route("/phone-app", get(phone_app::send))
        .route("/picture", post(picture::keep).layer(DefaultBodyLimit::max(BIGGEST_PICTURE)));
    words
        .merge(files)
        .layer(middleware::from_fn_with_state(state.clone(), only_paired))
        .route("/pair", post(pair::pair))
        .with_state(state)
}

/// The hash of the key a request came with.
#[derive(Clone)]
struct Key(String);

impl State {
    fn knows(&self, key: &Key) -> bool {
        self.store().phone_is_known(&key.0).unwrap_or(false)
    }
}

/// Everything but pairing needs a paired phone's key.
async fn only_paired(At(state): App, mut request: Request, next: Next) -> Response {
    let key = request.headers().get(AUTHORIZATION).and_then(|v| v.to_str().ok()).and_then(|v| v.strip_prefix("Bearer "));
    match key.map(|k| Key(auth::hash(k.as_bytes()))).filter(|k| state.knows(k)) {
        Some(key) => {
            request.extensions_mut().insert(key);
            next.run(request).await
        }
        None => {
            // Hanging up on a request that is still arriving can lose the answer.
            let rest = to_bytes(request.into_body(), MOST_FROM_STRANGERS);
            let _ = tokio::time::timeout(Duration::from_secs(5), rest).await;
            stranger()
        }
    }
}

fn stranger() -> Response {
    refuse(StatusCode::UNAUTHORIZED, "This phone isn't paired.")
}

fn refuse(code: StatusCode, why: &str) -> Response {
    (code, Json(json!({ "error": why }))).into_response()
}

/// Anything that goes wrong, said in plain words.
struct Problem(anyhow::Error);

impl<E: Into<anyhow::Error>> From<E> for Problem {
    fn from(e: E) -> Self {
        Self(e.into())
    }
}

impl IntoResponse for Problem {
    fn into_response(self) -> Response {
        refuse(StatusCode::BAD_REQUEST, &format!("{:#}", self.0))
    }
}
