use std::path::Path;

use anyhow::{Context, ensure};
use dibs_core::{
    Mode, Store,
    claude::{EFFORTS, MODELS},
    paths,
};
use serde::Deserialize;

/// Only what is in here changes.
#[derive(Deserialize)]
pub struct Change {
    project: i64,
    auto_accept: Option<bool>,
    mode: Option<String>,
    workers: Option<i64>,
    model: Option<String>,
    effort: Option<String>,
    notes: Option<String>,
    branch: Option<String>,
    docs: Option<String>,
    game: Option<String>,
    /// Counts for every project.
    pause_at: Option<i64>,
}

pub fn save(store: &Store, c: Change) -> anyhow::Result<()> {
    let mut p = store.project(c.project)?;
    p.auto_accept = c.auto_accept.unwrap_or(p.auto_accept);
    p.max_workers = c.workers.unwrap_or(p.max_workers).clamp(1, 4);
    p.notes = c.notes.unwrap_or(p.notes);
    if let Some(mode) = c.mode {
        p.mode = Mode::parse(&mode);
    }
    if let Some(model) = c.model {
        p.model = known(MODELS, model)?;
    }
    if let Some(effort) = c.effort {
        p.effort = known(EFFORTS, effort)?;
    }
    // Left empty: keep the branch it had.
    if let Some(branch) = c.branch.filter(|b| !b.trim().is_empty()) {
        p.base_branch = branch;
    }
    if let Some(docs) = c.docs {
        p.docs = folder(&docs)?;
    }
    if let Some(game) = c.game {
        p.game = folder(&game)?;
    }
    store.save_project(&p)?;
    if let Some(at) = c.pause_at {
        ensure!((1..=100).contains(&at), "Pick a part of the limit between 1 and 100.");
        store.set_setting("pause_at", &at.to_string())?;
    }
    Ok(())
}

fn known(options: &[(&str, &str)], key: String) -> anyhow::Result<String> {
    options.iter().find(|(k, _)| *k == key).with_context(|| format!("dibs on your PC doesn't know {key}."))?;
    Ok(key)
}

fn folder(path: &str) -> anyhow::Result<String> {
    if path.is_empty() {
        return Ok(String::new());
    }
    let dir = paths::normalize(Path::new(path));
    ensure!(dir.is_dir(), "{} can't be opened.", dir.display());
    Ok(dir.to_string_lossy().into())
}
