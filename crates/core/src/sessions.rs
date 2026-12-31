//! Your saved Claude Code sessions for a folder, read from Claude's own files.

use std::{
    collections::HashSet,
    fs::File,
    io::{BufRead, BufReader, Read, Seek, SeekFrom},
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

use serde_json::Value;

use crate::{host, paths};

pub struct SavedSession {
    pub id: String,
    pub title: String,
    pub last_used: i64,
}

/// Titles are written again and again, so the newest is near the end.
const TAIL: u64 = 256 * 1024;
const HEAD: u64 = 256 * 1024;
const MOST: usize = 40;

/// Newest first. Sessions that dibs started for its own agents are left out.
pub fn saved(project: &Path) -> Vec<SavedSession> {
    let mut files = session_files(&folder(project));
    files.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    files
        .into_iter()
        .filter_map(|(last_used, p)| {
            let id = p.file_stem()?.to_string_lossy().to_string();
            let title = title(&p)?;
            (!title.starts_with("dibs ")).then_some(SavedSession { id, title, last_used })
        })
        .take(MOST)
        .collect()
}

/// Where Claude keeps this session.
pub fn file(project: &Path, id: &str) -> PathBuf {
    folder(project).join(format!("{id}.jsonl"))
}

/// A folder you have used Claude Code in.
pub struct UsedFolder {
    pub path: PathBuf,
    pub last_used: i64,
}

/// Every folder you used Claude Code in that still exists, newest first.
/// Copies that dibs made for its workers are left out, and so are the home
/// folder and temporary ones, which aren't projects.
pub fn used_folders() -> Vec<UsedFolder> {
    let Ok(dir) = std::fs::read_dir(claude_home().join("projects")) else { return Vec::new() };
    let mut found: Vec<UsedFolder> = dir
        .flatten()
        .filter_map(|d| newest_session(&d.path()))
        .filter_map(|(last_used, file)| Some(UsedFolder { path: paths::normalize(&working_folder(&file)?), last_used }))
        .filter(|f| could_be_project(&f.path))
        .collect();
    found.sort_by_key(|f| std::cmp::Reverse(f.last_used));
    let mut seen = HashSet::new();
    found.retain(|f| seen.insert(f.path.clone()));
    found
}

/// Not the places a terminal happens to open in: your user folder and what is
/// above it, Windows, temporary folders, and copies made for workers.
pub fn could_be_project(dir: &Path) -> bool {
    let dir = paths::normalize(dir);
    let under = |var: &str| std::env::var_os(var).is_some_and(|v| dir.starts_with(paths::normalize(Path::new(&v))));
    dir.is_dir()
        && dir.parent().is_some()
        && !paths::normalize(&host::user_home()).starts_with(&dir)
        && !dir.starts_with(paths::normalize(&std::env::temp_dir()))
        && !under("SystemRoot")
        && !is_worker_copy(&dir)
}

fn is_worker_copy(p: &Path) -> bool {
    p.ancestors().any(|a| a.extension().is_some_and(|x| x == "dibs"))
}

/// When you last used Claude in this folder.
pub fn last_used(project: &Path) -> Option<i64> {
    newest_session(&folder(project)).map(|(at, _)| at)
}

fn newest_session(dir: &Path) -> Option<(i64, PathBuf)> {
    session_files(dir).into_iter().max_by_key(|(at, _)| *at)
}

/// The folder a session started in, which its first lines say.
fn working_folder(file: &Path) -> Option<PathBuf> {
    BufReader::new(File::open(file).ok()?.take(HEAD)).lines().map_while(Result::ok).find_map(|l| {
        let v: Value = serde_json::from_str(&l).ok()?;
        v["cwd"].as_str().map(PathBuf::from)
    })
}

fn session_files(dir: &Path) -> Vec<(i64, PathBuf)> {
    let Ok(dir) = std::fs::read_dir(dir) else { return Vec::new() };
    dir.flatten()
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "jsonl"))
        .filter_map(|p| {
            let at = p.metadata().ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
            Some((at.as_secs() as i64, p))
        })
        .collect()
}

fn claude_home() -> PathBuf {
    std::env::var_os("CLAUDE_CONFIG_DIR").map_or_else(|| host::user_home().join(".claude"), PathBuf::from)
}

/// Claude names a project's folder after its path, with dashes for anything
/// that isn't a letter or a digit.
fn folder(project: &Path) -> PathBuf {
    let name: String =
        project.to_string_lossy().chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '-' }).collect();
    claude_home().join("projects").join(name)
}

/// The name you gave it, else Claude's own title, else what you last asked.
fn title(file: &Path) -> Option<String> {
    let mut f = File::open(file).ok()?;
    let len = f.metadata().ok()?.len();
    f.seek(SeekFrom::Start(len.saturating_sub(TAIL))).ok()?;
    let mut bytes = Vec::new();
    f.read_to_end(&mut bytes).ok()?;
    let text = String::from_utf8_lossy(&bytes);
    let last = |kind: &str, key: &str| {
        text.lines().rev().filter(|l| l.contains(kind)).find_map(|l| {
            let v: Value = serde_json::from_str(l).ok()?;
            (v["type"] == kind).then(|| v[key].as_str().map(str::to_string))?
        })
    };
    last("custom-title", "customTitle")
        .or_else(|| last("ai-title", "aiTitle"))
        .or_else(|| last("last-prompt", "lastPrompt"))
        .or_else(|| first_prompt(file))
        .map(|t| t.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(120).collect())
        .filter(|t: &String| !t.is_empty())
}

fn first_prompt(file: &Path) -> Option<String> {
    BufReader::new(File::open(file).ok()?).lines().take(200).map_while(Result::ok).find_map(|l| {
        let v: Value = serde_json::from_str(&l).ok()?;
        (v["type"] == "user").then(|| v["message"]["content"].as_str().map(str::to_string))?
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn folder_names_match_claude() {
        let f = folder(Path::new(r"C:\Users\Me\my.app_2"));
        assert!(f.ends_with("projects/C--Users-Me-my-app-2"), "{}", f.display());
    }

    #[test]
    fn a_session_says_where_it_started() {
        let file = std::env::temp_dir().join(format!("dibs-cwd-{}.jsonl", std::process::id()));
        std::fs::write(&file, "{\"type\":\"mode\"}\nnot json\n{\"type\":\"user\",\"cwd\":\"F:\\\\Worlds\\\\Nadir\"}\n").unwrap();
        assert_eq!(working_folder(&file), Some(PathBuf::from(r"F:\Worlds\Nadir")));
        std::fs::remove_file(file).unwrap();
        assert!(is_worker_copy(Path::new("/src/game.dibs/card-3")) && !is_worker_copy(Path::new("/src/dibs")));
    }

    #[test]
    fn a_fresh_terminal_is_not_in_a_project() {
        let home = host::user_home();
        assert!(!could_be_project(&home) && !could_be_project(home.parent().unwrap()));
        assert!(!could_be_project(&std::env::temp_dir()));
        assert!(could_be_project(Path::new(env!("CARGO_MANIFEST_DIR"))));
    }

    #[test]
    fn best_title_wins() {
        let file = std::env::temp_dir().join(format!("dibs-title-{}.jsonl", std::process::id()));
        std::fs::write(
            &file,
            r#"{"type":"last-prompt","lastPrompt":"fix it"}
{"type":"ai-title","aiTitle":"Old title"}
{"type":"ai-title","aiTitle":"Fix the menu"}
"#,
        )
        .unwrap();
        assert_eq!(title(&file).as_deref(), Some("Fix the menu"));
        std::fs::remove_file(file).unwrap();
    }
}
