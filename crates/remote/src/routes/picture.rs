//! Pictures from the phone, and pictures to look at on it.

use std::fs;

use anyhow::{Context, ensure};
use axum::{
    Json,
    body::Bytes,
    extract::{Path, State as At},
    http::header::CONTENT_TYPE,
    response::{IntoResponse, Response},
};
use dibs_core::paths;
use serde_json::{Value, json};

use super::{App, Problem};

/// Keep a photo and give it a name to use in a message.
pub async fn keep(bytes: Bytes) -> Result<Json<Value>, Problem> {
    let kind = kind(&bytes).filter(|k| matches!(*k, "jpeg" | "png")).context("Only JPEG and PNG pictures work.")?;
    let name = format!("phone-{}.{}", uuid::Uuid::new_v4().simple(), if kind == "jpeg" { "jpg" } else { kind });
    fs::create_dir_all(paths::images())?;
    fs::write(paths::images().join(&name), &bytes)?;
    Ok(Json(json!({ "name": name })))
}

fn kind(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [0xff, 0xd8, 0xff, ..] => Some("jpeg"),
        [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n', ..] => Some("png"),
        [b'G', b'I', b'F', b'8', ..] => Some("gif"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("webp"),
        _ => None,
    }
}

/// The files behind those names. Only pictures that came from a phone count,
/// so a name can never point anywhere else on this PC.
pub fn find(names: &[String]) -> anyhow::Result<Vec<String>> {
    names.iter().map(|n| {
        let plain = n.starts_with("phone-") && n.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.');
        let file = paths::images().join(n);
        ensure!(plain && file.is_file(), "That picture didn't arrive. Add it again.");
        Ok(file.to_string_lossy().into_owned())
    }).collect()
}

pub async fn of_card(At(state): App, Path((card, n)): Path<(i64, usize)>) -> Result<Response, Problem> {
    show(state.store().card(card)?.images.get(n))
}

pub async fn of_line(At(state): App, Path((project, line, n)): Path<(i64, i64, usize)>) -> Result<Response, Problem> {
    let chat = state.store().chat(project)?;
    show(chat.iter().find(|l| l.id == line).and_then(|l| l.images.get(n)))
}

/// Agents put files on cards too, so only what really is a picture goes out.
fn show(file: Option<&String>) -> Result<Response, Problem> {
    let bytes = file.and_then(|f| fs::read(f).ok()).context("That picture is gone.")?;
    let kind = kind(&bytes).context("That file isn't a picture.")?;
    Ok(([(CONTENT_TYPE, format!("image/{kind}"))], bytes).into_response())
}
