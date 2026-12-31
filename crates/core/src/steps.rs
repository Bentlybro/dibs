//! What an agent is doing, in plain words. The log keeps the tool's own name;
//! this is for people.

use crate::{Event, EventKind};

pub const RESULT: &str = "Output";
pub const FAILED: &str = "Failed";

/// One thing an agent did: "Reading", and "Foo.cs".
#[derive(Debug, PartialEq)]
pub struct Step {
    pub what: String,
    pub about: String,
}

impl Step {
    pub fn line(&self) -> String {
        if self.about.is_empty() { self.what.clone() } else { format!("{}: {}", self.what, self.about) }
    }
}

/// Read a tool line from the log, like "Read: C:/x/Foo.cs".
pub fn plain(title: &str) -> Step {
    let (name, about) = title.split_once(": ").unwrap_or((title, ""));
    let step = |what: &str, about: &str| Step { what: what.into(), about: about.trim().into() };
    match name {
        "Bash" | "PowerShell" => step("Running a command", about),
        "Read" => step("Reading", file_name(about)),
        "Edit" | "MultiEdit" | "NotebookEdit" => step("Editing", file_name(about)),
        "Write" => step("Writing", file_name(about)),
        "Grep" | "Glob" => step("Searching the files", about),
        "WebSearch" => step("Searching the web", about),
        "WebFetch" => step("Reading a web page", about),
        "Task" | "Agent" => step("Asking a helper", about),
        "Skill" => step("Reading a skill", about),
        "TodoWrite" => step("Updating its own list", ""),
        "ReadMcpResourceTool" | "ListMcpResourcesTool" => step("Looking something up in an app", about),
        _ => match name.strip_prefix("mcp__").and_then(|n| n.split_once("__")) {
            Some((app, tool)) => step(&app_name(app), format!("{} {about}", words(tool)).trim()),
            // Without anything to say about it, an app's tool is logged as "app: tool".
            None if !about.is_empty() && !about.contains(' ') => step(&app_name(name), &words(about)),
            None => step(&words(name), about),
        },
    }
}

/// What a card's newest log line says about right now.
pub fn now(kind: EventKind, title: &str) -> String {
    match kind {
        EventKind::Tool if result_of(kind, title).is_none() => plain(title).line(),
        _ => "Thinking".into(),
    }
}

/// If this line is what a tool gave back, the title of the call it answers.
/// Empty when the log doesn't say which one.
pub fn result_of(kind: EventKind, title: &str) -> Option<&str> {
    let mark = match kind {
        EventKind::Tool => RESULT,
        EventKind::Error => FAILED,
        _ => return None,
    };
    let rest = title.strip_prefix(mark)?;
    if rest.is_empty() { Some("") } else { rest.strip_prefix(": ") }
}

/// A line of the log as you'd want to read it.
pub enum Row<'a> {
    Said(&'a Event),
    /// A tool call and, once it is back, what it gave.
    Did { call: &'a Event, result: Option<&'a Event> },
}

/// Put every result with the call it belongs to.
pub fn rows(events: &[Event]) -> Vec<Row<'_>> {
    let mut rows: Vec<Row> = Vec::new();
    // Calls still waiting for their result, by their place in `rows`.
    let mut open: Vec<(usize, &str)> = Vec::new();
    for e in events {
        if let Some(of) = result_of(e.kind, &e.title) {
            let at = match of {
                "" if open.len() == 1 => Some(0),
                "" => None,
                _ => open.iter().position(|(_, title)| *title == of),
            };
            match at.map(|at| open.remove(at).0) {
                Some(row) => {
                    if let Row::Did { result, .. } = &mut rows[row] {
                        *result = Some(e);
                    }
                }
                None => rows.push(Row::Said(e)),
            }
        } else if e.kind == EventKind::Tool {
            open.push((rows.len(), &e.title));
            rows.push(Row::Did { call: e, result: None });
        } else {
            if e.kind == EventKind::Board {
                // A new run: whatever was still open will never answer.
                open.clear();
            }
            rows.push(Row::Said(e));
        }
    }
    rows
}

fn file_name(path: &str) -> &str {
    path.rsplit(['/', '\\']).next().unwrap_or(path)
}

/// "UnityMCP" is "Unity" to a person.
fn app_name(server: &str) -> String {
    let short = server.strip_suffix("MCP").or_else(|| server.strip_suffix("-mcp")).unwrap_or(server);
    words(if short.is_empty() { server } else { short })
}

/// "execute_code" to "Execute code".
fn words(name: &str) -> String {
    let spaced = name.replace(['_', '-'], " ");
    let mut c = spaced.trim().chars();
    c.next().map(|f| f.to_uppercase().chain(c).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn event(id: i64, kind: EventKind, title: &str) -> Event {
        Event { id, card_id: 1, ts: 0, kind, who: "worker".into(), title: title.into(), body: String::new() }
    }

    #[test]
    fn speaks_plainly() {
        assert_eq!(plain("Read: C:\\a b\\Foo.cs").line(), "Reading: Foo.cs");
        assert_eq!(plain("UnityMCP: execute_code").line(), "Unity: Execute code");
        assert_eq!(plain("mcp__UnityMCP__manage_editor: play").line(), "Unity: Manage editor play");
        assert_eq!(plain("Bash: Run the tests").line(), "Running a command: Run the tests");
        assert_eq!(plain("SomethingNew").line(), "SomethingNew");
        assert_eq!(now(EventKind::Tool, "Output: Bash: x"), "Thinking");
    }

    #[test]
    fn results_go_with_their_calls() {
        let log = [
            event(1, EventKind::Tool, "Bash: a"),
            event(2, EventKind::Tool, "Read: b"),
            event(3, EventKind::Tool, "Output: Read: b"),
            event(4, EventKind::Error, "Failed: Bash: a"),
            event(5, EventKind::Tool, "Bash: c"),
            event(6, EventKind::Tool, "Output"),
        ];
        let pairs: Vec<_> = rows(&log)
            .iter()
            .map(|r| match r {
                Row::Did { call, result } => (call.id, result.map(|e| e.id)),
                Row::Said(e) => (e.id, None),
            })
            .collect();
        assert_eq!(pairs, [(1, Some(4)), (2, Some(3)), (5, Some(6))]);
    }

    /// Older logs don't say which call a result answers. Don't guess.
    #[test]
    fn unclear_results_stand_alone() {
        let log = [event(1, EventKind::Tool, "Bash: a"), event(2, EventKind::Tool, "Bash: b"), event(3, EventKind::Tool, "Output")];
        assert_eq!(rows(&log).len(), 3);
    }
}
