use std::{
    path::{Path, PathBuf},
    process::Command,
};

use dibs_core::{Card, Phase, Project};

use super::{Session, board_tools, headless, open_docs, pick_claude};
use crate::prompts;

/// Things a worker must not do on its own, whatever its card says.
const WORKER_DENIED: &[&str] =
    &["Bash(git push:*)", "PowerShell(git push:*)", "EnterWorktree", "ExitWorktree", "CronCreate", "ScheduleWakeup", "RemoteTrigger"];
const CHECKER_DENIED: &[&str] = &["Edit", "Write", "NotebookEdit"];

/// A run for one card.
pub fn worker(project: &Project, card: &Card, dir: &Path, session: &Session) -> Command {
    let role = match card.phase {
        Phase::Work => "worker",
        Phase::Check => "checker",
    };
    let mut cmd = headless();
    cmd.current_dir(dir)
        .env("DIBS_CARD", card.id.to_string())
        .env("DIBS_ROLE", role)
        .args(["--name", &format!("dibs {role} #{}: {}", card.id, card.title)])
        .arg("--append-system-prompt")
        .arg(prompts::rules(project, card))
        .arg("--mcp-config")
        .arg(board_tools(role, "--card", card.id));
    // Workers can't answer the "trust this server?" prompt, so pass the
    // project's own servers in by hand.
    let own: PathBuf = Path::new(&project.path).join(".mcp.json");
    if own.is_file() {
        cmd.arg(own);
    }
    cmd.args(["--allowedTools", "mcp__dibs"]).arg("--disallowedTools").args(WORKER_DENIED);
    if card.phase == Phase::Check {
        cmd.args(CHECKER_DENIED);
    }
    pick_claude(&mut cmd, project);
    open_docs(&mut cmd, project);
    session.apply(&mut cmd);
    cmd
}
