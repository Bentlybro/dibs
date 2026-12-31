use anyhow::Context;
use axum::{
    http::header::CONTENT_TYPE,
    response::{IntoResponse, Response},
};

use super::Problem;
use crate::phone_app;

/// The newest version of the phone app.
pub async fn send() -> Result<Response, Problem> {
    let (_, file) = phone_app::newest().context("There is no newer version on your PC.")?;
    let bytes = tokio::task::spawn_blocking(move || std::fs::read(file)).await??;
    Ok(([(CONTENT_TYPE, "application/vnd.android.package-archive")], bytes).into_response())
}
