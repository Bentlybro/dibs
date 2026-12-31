//! A text file about a problem, for you to read and send yourself. It has
//! versions and dibs' own errors: no cards, no chats and no code.

use std::fmt::Write;

use anyhow::Context;
use dibs_core::{Store, host, paths, time};
use dibs_runner::ready::Ready;

use super::pictures;

const ERRORS: i64 = 15;
const LONGEST: usize = 400;

/// Write it and open it.
pub fn make(store: &Store, ready: Option<&Ready>, problem: Option<&str>) -> anyhow::Result<()> {
    let dir = paths::reports();
    std::fs::create_dir_all(&dir)?;
    let file = dir.join(format!("dibs-report-{}.txt", time::now()));
    std::fs::write(&file, text(store, ready, problem)?).context("could not write the report")?;
    pictures::view(&file.to_string_lossy())
}

fn text(store: &Store, ready: Option<&Ready>, problem: Option<&str>) -> anyhow::Result<String> {
    let mut out = String::from("What were you doing, and what happened? Write it here:\n\n\n\n");
    out += "--- Read this before you send it. Take out anything you'd rather keep to yourself. ---\n\n";
    writeln!(out, "dibs {} on {} {}", env!("CARGO_PKG_VERSION"), std::env::consts::OS, std::env::consts::ARCH)?;
    writeln!(out, "{}", system())?;
    match ready {
        Some(r) => writeln!(out, "Claude Code: {:?}\nGit: {:?}", r.claude, r.git)?,
        None => writeln!(out, "Claude Code and git: still being checked")?,
    }
    if let Some(p) = problem {
        writeln!(out, "\nOn screen: {}", short(p))?;
    }
    writeln!(out, "\nLast errors, newest first:")?;
    for (ts, title, body) in store.troubles(ERRORS)? {
        writeln!(out, "- {}: {title}: {}", time::ago(ts), short(&body))?;
    }
    if let Ok(crash) = std::fs::read_to_string(paths::crash_file()) {
        let lines: Vec<&str> = crash.lines().collect();
        writeln!(out, "\nCrashes:\n{}", lines[lines.len().saturating_sub(20)..].join("\n"))?;
    }
    Ok(without_you(&out))
}

fn short(s: &str) -> String {
    s.chars().take(LONGEST).collect::<String>().replace('\n', " ")
}

/// Your user folder has your name in it.
fn without_you(text: &str) -> String {
    let home = host::user_home().to_string_lossy().into_owned();
    if home.len() < 4 {
        return text.into();
    }
    text.replace(&home, "~").replace(&home.replace('\\', "/"), "~").replace(&home.replace('\\', "\\\\"), "~")
}

fn system() -> String {
    if cfg!(windows) {
        let out = dibs_core::process::quiet("cmd").args(["/c", "ver"]).output();
        return out.map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string()).unwrap_or_default();
    }
    let info = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
    let name = info.lines().find_map(|l| l.strip_prefix("PRETTY_NAME=")).unwrap_or("Linux").trim_matches('"').to_string();
    let desktop = std::env::var("XDG_CURRENT_DESKTOP").unwrap_or_default();
    let session = std::env::var("XDG_SESSION_TYPE").unwrap_or_default();
    format!("{name} {desktop} {session}").trim().to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn says_what_broke_but_not_who_you_are() {
        let dir = std::env::temp_dir().join(format!("dibs-report-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("p")).unwrap();
        let store = Store::open(&dir.join("board.db")).unwrap();
        let p = store.add_project(&dir.join("p")).unwrap();
        let card = store.add_card(p.id, &dibs_core::NewCard::from_thought("secret plan"), "you").unwrap();
        let home = host::user_home().to_string_lossy().into_owned();
        store.log(card.id, dibs_core::EventKind::Error, "board", "Could not run this card", &format!("no such file {home}/x")).unwrap();
        store.log(card.id, dibs_core::EventKind::Error, "worker", "Bash", "my code").unwrap();
        let text = text(&store, None, Some("Uh oh")).unwrap();
        assert!(text.contains("no such file ~/x") && text.contains("Uh oh") && text.contains(env!("CARGO_PKG_VERSION")), "{text}");
        assert!(!text.contains(&home) && !text.contains("secret plan") && !text.contains("my code"), "{text}");
        drop(store);
        let _ = std::fs::remove_dir_all(dir);
    }
}
