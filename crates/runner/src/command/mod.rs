//! Builds the `claude` command lines.

mod planner;
mod program;
mod session;
mod worker;

use std::process::Command;

use dibs_core::{Project, paths, process};

pub use planner::{chat, planner};
pub use program::program;
pub use session::session;
pub use worker::worker;

/// Set when dibs is started from inside a Claude session. They would make a
/// worker think it is part of that session.
const INHERITED: &[&str] = &[
    "CLAUDECODE",
    "CLAUDE_PID",
    "CLAUDE_EFFORT",
    "CLAUDE_CODE_CHILD_NOTES_DIR",
    "CLAUDE_CODE_CHILD_SESSION",
    "CLAUDE_CODE_ENTRYPOINT",
    "CLAUDE_CODE_EXECPATH",
    "CLAUDE_CODE_MESSAGING_SOCKET",
    "CLAUDE_CODE_MESSAGING_TOKEN",
    "CLAUDE_CODE_PLUGIN_DIRS",
    "CLAUDE_CODE_SESSION_ATTENDED",
    "CLAUDE_CODE_SESSION_ID",
    "CLAUDE_CODE_SSE_PORT",
    "CLAUDE_CODE_STARTER_READS_FOLDER_SETTINGS",
];

pub enum Session {
    New(String),
    Resume(String),
    /// Carry on in a copy, leaving the original session as it was.
    Copy(String),
}

impl Session {
    fn apply(&self, cmd: &mut Command) {
        match self {
            Self::New(id) => cmd.args(["--session-id", id]),
            Self::Resume(id) => cmd.args(["--resume", id]),
            Self::Copy(id) => cmd.args(["--resume", id, "--fork-session"]),
        };
    }
}

fn clean(mut cmd: Command) -> Command {
    for v in INHERITED {
        cmd.env_remove(v);
    }
    cmd
}

/// Claude in the terminal you are in.
fn interactive() -> Command {
    clean(Command::new(program()))
}

/// Claude in the background: the prompt goes in through stdin, JSON comes out,
/// and nobody is there to answer a permission question.
fn headless() -> Command {
    // Claude refuses to start when an added folder is missing.
    let _ = std::fs::create_dir_all(paths::images());
    let _ = std::fs::create_dir_all(paths::chats());
    let mut cmd = clean(process::quiet(program()));
    cmd.args(["-p", "--verbose", "--output-format", "stream-json", "--no-chrome"])
        .args(["--permission-mode", "auto", "--permission-prompts", "none"])
        .arg("--add-dir")
        .arg(paths::images())
        .arg("--add-dir")
        .arg(paths::chats());
    cmd
}

/// The board's own tools, as an `--mcp-config` value.
fn board_tools(role: &str, flag: &str, id: i64) -> String {
    serde_json::json!({ "mcpServers": { "dibs": {
        "type": "stdio",
        "command": paths::sibling("dibs"),
        "args": ["mcp", "--role", role, flag, id.to_string()],
        "env": { "DIBS_HOME": paths::home() },
    }}})
    .to_string()
}

/// The exact Claude you picked for this project.
fn pick_claude(cmd: &mut Command, project: &Project) {
    cmd.args(["--model", &project.model, "--effort", &project.effort]);
}

/// Let it read the docs folder. Claude refuses to start when that is missing.
fn open_docs(cmd: &mut Command, project: &Project) {
    if std::path::Path::new(&project.docs).is_dir() {
        cmd.arg("--add-dir").arg(&project.docs);
    }
}

/// Instructions that also count in a resumed session. Without this, Claude
/// replays the instructions the session began with and ignores ours.
fn instruct(cmd: &mut Command, text: &str) {
    cmd.args(["--append-system-prompt", text, "--system-prompt-snapshot", "off"]);
}
