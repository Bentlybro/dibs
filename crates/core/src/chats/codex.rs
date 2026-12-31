//! Codex keeps an index of its chats in a SQLite file.

use std::path::{Path, PathBuf};

use anyhow::Context;
use rusqlite::{Connection, OpenFlags};

use super::{About, Chat, Source};
use crate::{host, paths};

/// Codex's older chats are packed, with this added to the name.
const PACKED: &str = ".zst";

pub fn home() -> PathBuf {
    std::env::var_os("CODEX_HOME").map_or_else(|| host::user_home().join(".codex"), PathBuf::from)
}

/// Empty when Codex was never used here.
pub fn all(home: &Path, about: &About) -> anyhow::Result<Vec<Chat>> {
    let Some(index) = index(home) else { return Ok(Vec::new()) };
    let db = Connection::open_with_flags(index, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    db.busy_timeout(std::time::Duration::from_secs(2))?;
    // Chats that Codex started by itself have JSON as their source.
    let mut q = db
        .prepare(
            "SELECT id, rollout_path, cwd, coalesce(nullif(name, ''), title), substr(first_user_message, 1, 400), updated_at FROM threads
             WHERE source NOT LIKE '{%' AND first_user_message <> ''",
        )
        .context("This version of Codex keeps its chats in a way dibs doesn't know yet.")?;
    let rows = q.query_map([], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, String>(4)?, r.get(5)?))
    })?;
    let mut chats = Vec::new();
    for row in rows {
        let (id, file, folder, title, first, last_used) = row?;
        let Some(file) = there(&simple(&file)) else { continue };
        let folder = simple(&folder);
        let near = folder.starts_with(&about.folder) || about.named_in(&title) || about.named_in(&first);
        let title = if title.trim().is_empty() { first } else { title };
        // Pasted files come first, then what you asked.
        let title = title.rsplit_once("## My request for Codex:").map_or(title.as_str(), |(_, asked)| asked);
        let title = title.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(120).collect();
        chats.push(Chat { source: Source::Codex, id, title, folder, file, last_used, near });
    }
    Ok(chats)
}

/// `state_5.sqlite`; the number goes up with new versions.
fn index(home: &Path) -> Option<PathBuf> {
    let number = |p: &Path| p.file_name()?.to_str()?.strip_prefix("state_")?.strip_suffix(".sqlite")?.parse::<u32>().ok();
    let files = std::fs::read_dir(home).ok()?.flatten().map(|e| e.path());
    files.filter_map(|p| Some((number(&p)?, p))).max().map(|(_, p)| p)
}

/// Without the `\\?\` that Codex often writes.
fn simple(path: &str) -> PathBuf {
    match path.strip_prefix(r"\\?\UNC\") {
        Some(share) => PathBuf::from(format!(r"\\{share}")),
        None => PathBuf::from(path.strip_prefix(r"\\?\").unwrap_or(path)),
    }
}

/// The index doesn't say whether a chat was packed since.
fn there(file: &Path) -> Option<PathBuf> {
    let mut packed = file.as_os_str().to_os_string();
    packed.push(PACKED);
    [file.to_path_buf(), PathBuf::from(packed)].into_iter().find(|p| p.is_file()).map(|p| paths::normalize(&p))
}
