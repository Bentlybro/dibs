//! For answers that take reading many files. Nothing else waits meanwhile.

use axum::Json;
use serde::Serialize;

use super::Problem;

pub async fn slowly<T: Serialize + Send + 'static>(work: impl FnOnce() -> anyhow::Result<T> + Send + 'static) -> Result<Json<T>, Problem> {
    Ok(Json(tokio::task::spawn_blocking(work).await??))
}
