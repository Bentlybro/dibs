//! Answers at once if there is news, or else as soon as there is.

use std::time::{Duration, Instant};

use axum::{
    Json,
    response::{IntoResponse, Response},
};
use serde::{Deserialize, Serialize};

use super::{Key, Problem, stranger};
use crate::state::State;

const LONGEST: u64 = 55;
const STEP: Duration = Duration::from_millis(400);

#[derive(Deserialize)]
pub struct Ask {
    /// The `rev` the phone already has.
    #[serde(default)]
    pub have: String,
    /// Seconds to hold the answer back while nothing has changed.
    #[serde(default)]
    pub wait: u64,
}

/// `look` gives the current `rev` and what to answer. A phone you forget
/// meanwhile is turned away on the spot.
pub async fn for_news<T: Serialize>(
    state: &State,
    key: &Key,
    ask: Ask,
    look: impl Fn() -> anyhow::Result<(String, T)>,
) -> Result<Response, Problem> {
    let until = Instant::now() + Duration::from_secs(ask.wait.min(LONGEST));
    loop {
        let (rev, answer) = look()?;
        if rev != ask.have || Instant::now() >= until {
            return Ok(Json(answer).into_response());
        }
        tokio::time::sleep(STEP).await;
        if !state.knows(key) {
            return Ok(stranger());
        }
    }
}
