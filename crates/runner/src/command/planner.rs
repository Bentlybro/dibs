use std::process::Command;

use dibs_core::Project;

use super::{Session, board_tools, headless, instruct, interactive, open_docs, pick_claude};
use crate::prompts;

/// The planner plans. Workers change files.
const DENIED: &[&str] = &["Edit", "Write", "NotebookEdit"];

/// The planner in the terminal you are in.
pub fn planner(project: &Project, extra: &[String]) -> Command {
    let mut cmd = set_up(interactive(), project, "planner");
    cmd.args(["--name", &format!("dibs planner: {}", project.name)]).args(extra);
    cmd
}

/// The planner behind the box in the window, for one reply.
pub fn chat(project: &Project, session: &Session) -> Command {
    let mut cmd = set_up(headless(), project, "chat");
    cmd.env("DIBS_ROLE", "planner").env("DIBS_PROJECT", project.id.to_string());
    if let Session::New(_) = session {
        cmd.args(["--name", &format!("dibs planner: {}", project.name)]);
    }
    // So the window can say what it is writing, not just "Thinking".
    cmd.arg("--include-partial-messages");
    session.apply(&mut cmd);
    cmd
}

fn set_up(mut cmd: Command, project: &Project, role: &str) -> Command {
    cmd.current_dir(&project.path);
    pick_claude(&mut cmd, project);
    open_docs(&mut cmd, project);
    instruct(&mut cmd, &prompts::planner(project));
    cmd.arg("--mcp-config")
        .arg(board_tools(role, "--project", project.id))
        .args(["--allowedTools", "mcp__dibs"])
        .arg("--disallowedTools")
        .args(DENIED);
    cmd
}
