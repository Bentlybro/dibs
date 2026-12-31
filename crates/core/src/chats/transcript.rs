//! Pulls what was said out of a chat file: your words and the agent's. Tool
//! calls, pictures and what the program adds by itself are left out.

use std::{
    fs::File,
    io::{BufRead, BufReader, Read},
    path::Path,
};

use serde_json::Value;

use super::Source;

pub struct Said {
    pub you: bool,
    pub at: String,
    pub text: String,
    /// Said in passing while working, not an answer.
    pub aside: bool,
}

/// The kind of line is said right at its start. Some lines hold pictures and
/// are many megabytes, so only the ones that matter are looked into.
const START: usize = 400;

pub fn read(source: Source, file: &Path) -> anyhow::Result<Vec<Said>> {
    let raw = File::open(file)?;
    let packed = file.extension().is_some_and(|x| x == "zst");
    let plain: Box<dyn Read> = if packed {
        let mut d = zstd::Decoder::new(raw)?;
        d.window_log_max(31)?;
        Box::new(d)
    } else {
        Box::new(raw)
    };
    let mut lines = BufReader::with_capacity(1 << 20, plain);
    let (mut said, mut line) = (Vec::new(), Vec::new());
    loop {
        line.clear();
        if lines.read_until(b'\n', &mut line)? == 0 {
            return Ok(said);
        }
        // A chat that is open right now can end in half a line.
        let new = match source {
            Source::Codex => is_message(&line).then(|| serde_json::from_slice(&line).ok()).flatten().and_then(|v| codex(&v)),
            Source::Claude => serde_json::from_slice(&line).ok().and_then(|v| claude(&v)),
        };
        said.extend(new);
    }
}

fn is_message(line: &[u8]) -> bool {
    let start = String::from_utf8_lossy(&line[..line.len().min(START)]);
    start.contains(r#""type":"response_item""#) && start.contains(r#""type":"message""#)
}

fn codex(v: &Value) -> Option<Said> {
    let p = &v["payload"];
    let you = match p["role"].as_str()? {
        "user" => true,
        "assistant" => false,
        _ => return None,
    };
    let text = words(&p["content"], you)?;
    Some(Said { you, at: time(v), text, aside: p["phase"] == "commentary" })
}

fn claude(v: &Value) -> Option<Said> {
    let you = match v["type"].as_str()? {
        "user" => true,
        "assistant" => false,
        _ => return None,
    };
    if v["isMeta"] == true || v["isSidechain"] == true || v["isCompactSummary"] == true {
        return None;
    }
    let text = words(&v["message"]["content"], you)?;
    Some(Said { you, at: time(v), text, aside: v["message"]["stop_reason"] == "tool_use" })
}

fn time(v: &Value) -> String {
    // 2026-12-20T14:02:45.930Z -> 2026-12-20 14:02
    v["timestamp"].as_str().unwrap_or_default().chars().take(16).collect::<String>().replace('T', " ")
}

fn words(content: &Value, you: bool) -> Option<String> {
    let parts: Vec<&str> = match content {
        Value::String(s) => vec![s],
        Value::Array(a) => a.iter().filter_map(|p| p["text"].as_str()).collect(),
        _ => return None,
    };
    let kept: Vec<&str> = parts.into_iter().map(str::trim).filter(|t| !t.is_empty() && !(you && added_by_program(t))).collect();
    (!kept.is_empty()).then(|| kept.join("\n\n"))
}

/// Notes that Codex and Claude Code put in your name.
fn added_by_program(text: &str) -> bool {
    const TAGS: &[&str] = &[
        "<environment_context", "<user_instructions", "<turn_aborted", "<skill", "<subagent", "<permissions", "<collaboration_mode", "<system-reminder",
        "<task-notification", "<local-command", "<command-", "<bash-", "# AGENTS.md instructions", "Caveat: The messages below", "[Request interrupted",
    ];
    TAGS.iter().any(|t| text.starts_with(t))
}
