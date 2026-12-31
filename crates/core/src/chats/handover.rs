//! Writes an earlier chat to a file that a Claude can read and search.

use std::{fmt::Write, path::{Path, PathBuf}};

use anyhow::ensure;

use super::{Chat, transcript};
use crate::paths;

/// Up to this size what was said in passing stays in too.
const SMALL: usize = 200_000;
/// Nobody needs all of a pasted log.
const LONGEST: usize = 12_000;

/// Can take a while: Codex chats can be gigabytes, mostly pictures.
pub fn handover(chat: &Chat) -> anyhow::Result<PathBuf> {
    let said = transcript::read(chat.source, &chat.file)?;
    ensure!(!said.is_empty(), "There is nothing to read in that chat.");
    let all: usize = said.iter().map(|s| s.text.len()).sum();
    let agent = chat.source.name();
    let mut out = format!(
        "# {}\n\nAn earlier {agent} chat, held in {}. Tool calls and pictures are left out{}.\n",
        chat.title,
        chat.folder.display(),
        if all > SMALL { ", and so is most of what was said in passing" } else { "" }
    );
    for s in said.iter().filter(|s| all <= SMALL || !s.aside) {
        let who = if s.you { "The person" } else { agent };
        write!(out, "\n## {who}, {}\n\n{}\n", s.at, short(&s.text))?;
    }
    let dir = paths::chats();
    std::fs::create_dir_all(&dir)?;
    let file = dir.join(format!("{}-{}.md", agent.to_lowercase(), chat.id));
    std::fs::write(&file, out)?;
    Ok(file)
}

fn short(text: &str) -> String {
    match text.char_indices().nth(LONGEST) {
        Some((at, _)) => format!("{}\n[{} more characters left out]", &text[..at], text[at..].chars().count()),
        None => text.into(),
    }
}

/// What the planner is told about it.
pub fn message(chat: &Chat, file: &Path) -> String {
    let kb = file.metadata().map_or(0, |m| m.len().div_ceil(1024));
    format!(
        "I worked on this before in {}, in a chat called \"{}\". What was said is in this file ({kb} KB):\n{}\n\n\
         Read the start for what I wanted and the end for where it stopped, and search the rest for decisions, what failed and what was left over. \
         It can be out of date: the project itself and what I tell you here win. Workers never see it, so put what matters on their cards.",
        chat.source.name(),
        chat.title,
        file.display()
    )
}

#[cfg(test)]
mod tests {
    use super::super::{About, Source, codex};

    /// A Codex folder as it looks on disk, with one packed chat.
    #[test]
    fn a_packed_codex_chat_becomes_readable() {
        let home = std::env::temp_dir().join(format!("dibs-codex-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&home);
        std::fs::create_dir_all(&home).unwrap();
        let line = |role: &str, phase: &str, text: &str| {
            serde_json::json!({ "timestamp": "2026-12-20T14:02:45.930Z", "type": "response_item", "payload": { "type": "message", "role": role, "content": [{ "text": text }], "phase": phase } })
        };
        // As Codex orders it; serde_json sorts keys, which puts them later.
        let order = |v: serde_json::Value| format!("{{\"timestamp\":{},\"type\":\"response_item\",\"payload\":{{\"type\":\"message\",{}\n", v["timestamp"], v["payload"].to_string()[1..].replace(",\"type\":\"message\"", "")).trim_end().to_string() + "}\n";
        let chat = [
            order(line("developer", "", "You are Codex")),
            order(line("user", "", "<environment_context>x</environment_context>")),
            order(line("user", "", "make the lifts work")),
            "{\"timestamp\":\"x\",\"type\":\"event_msg\",\"payload\":{\"type\":\"token_count\"}}\n".into(),
            order(line("assistant", "commentary", "Looking.")),
            order(line("assistant", "final_answer", "The lifts work. Doors are left.")),
            "{\"half a li".into(),
        ]
        .concat();
        let file = home.join("rollout-1.jsonl");
        std::fs::write(home.join("rollout-1.jsonl.zst"), zstd::encode_all(chat.as_bytes(), 3).unwrap()).unwrap();
        let db = rusqlite::Connection::open(home.join("state_5.sqlite")).unwrap();
        db.execute_batch("CREATE TABLE threads (id TEXT, rollout_path TEXT, cwd TEXT, title TEXT, name TEXT, first_user_message TEXT, updated_at INTEGER, source TEXT);").unwrap();
        let add = |id: &str, cwd: &str, title: &str, source: &str, path: &str| {
            db.execute("INSERT INTO threads VALUES (?1, ?2, ?3, 'long words', ?4, 'hi', 5, ?5)", [id, path, cwd, title, source]).unwrap();
        };
        // Codex writes Windows paths in their long form.
        let (long, worlds, elsewhere) = if cfg!(windows) { (r"\\?\", r"F:\Worlds\Portal", r"C:\Elsewhere") } else { ("", "/worlds/Portal", "/elsewhere") };
        let (path, portal) = (format!("{long}{}", file.display()), format!("{long}{worlds}"));
        add("one", &portal, "Fix lifts", "cli", &path);
        add("two", &portal, "helper", "{\"subagent\":1}", &path);
        add("three", elsewhere, "Portal co-op", "vscode", &path);
        add("four", elsewhere, "Taxes", "vscode", &path);
        add("gone", elsewhere, "Gone", "vscode", "C:/nowhere.jsonl");

        let chats = codex::all(&home, &About::new(worlds.as_ref(), "")).unwrap();
        let got: Vec<_> = chats.iter().map(|c| (c.id.as_str(), c.near)).collect();
        assert_eq!(got, [("one", true), ("three", true), ("four", false)]);

        let said = super::transcript::read(Source::Codex, &chats[0].file).unwrap();
        let said: Vec<_> = said.iter().map(|s| (s.you, s.text.as_str(), s.aside)).collect();
        assert_eq!(said, [(true, "make the lifts work", false), (false, "Looking.", true), (false, "The lifts work. Doors are left.", false)]);
        drop(db);
        let _ = std::fs::remove_dir_all(&home);
    }
}
