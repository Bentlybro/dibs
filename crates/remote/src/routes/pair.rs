use axum::{
    Json,
    extract::State as At,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Deserialize;
use serde_json::json;

use super::{App, Problem, refuse};
use crate::auth;

#[derive(Deserialize)]
pub struct Hello {
    code: String,
    name: String,
}

pub async fn pair(At(state): App, Json(hello): Json<Hello>) -> Result<Response, Problem> {
    if !state.pairing.redeem(&hello.code) {
        return Ok(refuse(StatusCode::FORBIDDEN, "That code has been used or is no longer on screen. Open Phone in dibs again."));
    }
    let key = auth::secret();
    let name: String = hello.name.trim().chars().take(60).collect();
    state.store().add_phone(if name.is_empty() { "Phone" } else { &name }, &auth::hash(key.as_bytes()))?;
    Ok(Json(json!({ "key": key })).into_response())
}
