use std::process::Command;

use dibs_core::Project;

use super::{board_tools, instruct, interactive, open_docs};
use crate::prompts;

/// One of your own Claude sessions, resumed in this terminal with the board
/// added. It keeps its memory and everything it could already do. Without an
/// id Claude shows its usual list to pick from.
pub fn session(project: &Project, extra: &[String]) -> Command {
    let mut cmd = interactive();
    cmd.current_dir(&project.path);
    open_docs(&mut cmd, project);
    instruct(&mut cmd, &prompts::session(project));
    cmd.arg("--mcp-config")
        .arg(board_tools("session", "--project", project.id))
        .args(["--allowedTools", "mcp__dibs"])
        .arg("--resume")
        .args(extra);
    cmd
}
