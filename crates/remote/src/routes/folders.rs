//! Folders on this PC, to pick one from the phone.

use std::path::{Path, PathBuf};

use anyhow::Context;
use axum::{Json, extract::Query, extract::State as At};
use dibs_core::{host, paths, sessions};
use serde::{Deserialize, Serialize};

use super::{App, Problem, slow::slowly};

#[derive(Deserialize)]
pub struct Ask {
    /// Empty for the places to start from.
    #[serde(default)]
    at: String,
}

#[derive(Serialize)]
pub struct Inside {
    at: String,
    /// The folder this one is in. Empty for the places to start from.
    up: Option<String>,
    folders: Vec<Folder>,
}

#[derive(Serialize)]
struct Folder {
    name: String,
    path: String,
}

impl Folder {
    fn new(path: PathBuf) -> Self {
        Self { name: name(&path), path: path.to_string_lossy().into() }
    }
}

/// The last part, or all of it for a drive.
pub fn name(path: &Path) -> String {
    path.file_name().unwrap_or(path.as_os_str()).to_string_lossy().into()
}

pub async fn look(Query(ask): Query<Ask>) -> Result<Json<Inside>, Problem> {
    slowly(move || {
        if ask.at.is_empty() {
            return Ok(Inside { at: String::new(), up: None, folders: starts().into_iter().map(Folder::new).collect() });
        }
        let dir = paths::normalize(Path::new(&ask.at));
        let found = std::fs::read_dir(&dir).with_context(|| format!("{} can't be opened.", dir.display()))?;
        let mut folders: Vec<PathBuf> = found.flatten().map(|f| f.path()).filter(|p| p.is_dir() && !name(p).starts_with(['.', '$'])).collect();
        folders.sort_by_key(|p| name(p).to_lowercase());
        let up = dir.parent().map(|p| p.to_string_lossy().into()).unwrap_or_default();
        Ok(Inside { at: dir.to_string_lossy().into(), up: Some(up), folders: folders.into_iter().map(Folder::new).collect() })
    })
    .await
}

fn starts() -> Vec<PathBuf> {
    let disks: Vec<PathBuf> =
        if cfg!(windows) { ('C'..='Z').map(|d| PathBuf::from(format!("{d}:\\"))).filter(|d| d.is_dir()).collect() } else { vec!["/".into()] };
    std::iter::once(host::user_home()).chain(disks).collect()
}

#[derive(Serialize)]
pub struct Used {
    #[serde(flatten)]
    folder: Folder,
    last_used: i64,
    added: bool,
}

/// The folders you've used Claude Code in.
pub async fn used(At(state): App) -> Result<Json<Vec<Used>>, Problem> {
    let have: Vec<String> = state.store().projects()?.into_iter().map(|p| p.path).collect();
    slowly(move || {
        let used = sessions::used_folders().into_iter();
        Ok(used.map(|f| Used { added: have.iter().any(|h| f.path.as_os_str() == h.as_str()), last_used: f.last_used, folder: Folder::new(f.path) }).collect())
    })
    .await
}
