//! Reads the JSON lines `claude -p --output-format stream-json` prints.

use dibs_core::usage::Window;
use serde_json::Value;

use crate::draft::Drafting;

#[derive(Debug, PartialEq)]
pub enum Item {
    /// `mode` is how it asks for permission, when it says so.
    Started { session: String, mode: String },
    Say(String),
    Tool { title: String, detail: String },
    /// What the tool called `of` gave back.
    Output { of: String, text: String, failed: bool },
    /// It is still writing this. Only when asked for partial messages.
    Drafting(String),
    Limits(Vec<Window>),
    Ended { failed: bool, text: String },
}

/// Not worth a line in the story: the board's own tools write to the card
/// themselves, and ToolSearch is Claude looking up how to call a tool.
fn is_noise(tool: &str) -> bool {
    tool.starts_with("mcp__dibs__") || tool == "ToolSearch"
}

#[derive(Default)]
pub struct Parser {
    skip: Vec<String>,
    /// Calls without a result yet: their id and title.
    open: Vec<(String, String)>,
    draft: Drafting,
}

impl Parser {
    pub fn line(&mut self, line: &str) -> Vec<Item> {
        let Ok(v) = serde_json::from_str::<Value>(line) else { return Vec::new() };
        // Lines from a worker's own subagents would drown the story.
        if v["parent_tool_use_id"].is_string() {
            return Vec::new();
        }
        match v["type"].as_str() {
            Some("system") if v["subtype"] == "init" => {
                let mode = v["permissionMode"].as_str().unwrap_or_default().to_string();
                v["session_id"].as_str().map(|s| Item::Started { session: s.into(), mode }).into_iter().collect()
            }
            Some("assistant") => blocks(&v).filter_map(|b| self.assistant(b)).collect(),
            Some("stream_event") => self.draft.event(&v["event"]).map(Item::Drafting).into_iter().collect(),
            Some("user") => blocks(&v).filter_map(|b| self.tool_result(b)).collect(),
            Some("rate_limit_event") => vec![Item::Limits(limits(&v["rate_limit_info"]))],
            Some("result") => vec![Item::Ended {
                failed: v["is_error"].as_bool().unwrap_or(false),
                text: v["result"].as_str().unwrap_or_default().to_string(),
            }],
            _ => Vec::new(),
        }
    }

    fn assistant(&mut self, b: &Value) -> Option<Item> {
        match b["type"].as_str()? {
            "text" => {
                let t = b["text"].as_str()?.trim();
                (!t.is_empty()).then(|| Item::Say(t.into()))
            }
            "tool_use" => {
                let name = b["name"].as_str()?;
                if is_noise(name) {
                    self.skip.push(b["id"].as_str()?.into());
                    return None;
                }
                let (title, detail) = describe(name, &b["input"]);
                if let Some(id) = b["id"].as_str() {
                    self.open.push((id.into(), title.clone()));
                }
                Some(Item::Tool { title, detail })
            }
            _ => None,
        }
    }

    fn tool_result(&mut self, b: &Value) -> Option<Item> {
        if b["type"] != "tool_result" {
            return None;
        }
        let id = b["tool_use_id"].as_str().unwrap_or_default();
        if let Some(at) = self.skip.iter().position(|s| s == id) {
            self.skip.swap_remove(at);
            return None;
        }
        let at = self.open.iter().position(|(call, _)| call == id);
        let of = at.map(|at| self.open.swap_remove(at).1).unwrap_or_default();
        let text = match &b["content"] {
            Value::String(s) => s.clone(),
            Value::Array(parts) => parts
                .iter()
                .map(|p| p["text"].as_str().map_or_else(|| format!("[{}]", p["type"].as_str().unwrap_or("data")), str::to_string))
                .collect::<Vec<_>>()
                .join("\n"),
            _ => String::new(),
        };
        Some(Item::Output { of, text, failed: b["is_error"].as_bool().unwrap_or(false) })
    }
}

fn blocks(v: &Value) -> impl Iterator<Item = &Value> {
    v["message"]["content"].as_array().into_iter().flatten()
}

/// A one-line title for a tool call, and its full input.
fn describe(name: &str, input: &Value) -> (String, String) {
    let field = |k: &str| input[k].as_str().map(str::to_string);
    let about = ["description", "file_path", "path", "pattern", "query", "url", "skill", "command", "action"].iter().find_map(|k| field(k));
    let title = match about {
        Some(a) => format!("{name}: {}", a.lines().next().unwrap_or_default().chars().take(140).collect::<String>()),
        None => name.replace("mcp__", "").replace("__", ": "),
    };
    let detail = field("command").unwrap_or_else(|| match input.as_object() {
        Some(m) if !m.is_empty() => serde_json::to_string_pretty(input).unwrap_or_default(),
        _ => String::new(),
    });
    (title, detail)
}

fn limits(info: &Value) -> Vec<Window> {
    let mut out: Vec<Window> = info["unifiedWindows"]
        .as_object()
        .into_iter()
        .flatten()
        .map(|(name, w)| Window {
            name: name.clone(),
            used: w["utilization"].as_f64().unwrap_or(0.0),
            resets_at: w["resetsAt"].as_i64().unwrap_or(0),
            blocked: w["status"] == "rejected",
        })
        .collect();
    let kind = info["rateLimitType"].as_str().unwrap_or("limit");
    if info["status"] == "rejected" {
        match out.iter_mut().find(|w| w.name == kind) {
            Some(w) => w.blocked = true,
            None => out.push(Window {
                name: kind.into(),
                used: 1.0,
                resets_at: info["resetsAt"].as_i64().unwrap_or(0),
                blocked: true,
            }),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_real_lines() {
        let mut p = Parser::default();
        assert_eq!(
            p.line(r#"{"type":"system","subtype":"init","session_id":"abc"}"#),
            [Item::Started { session: "abc".into(), mode: String::new() }]
        );
        let tool = r#"{"type":"assistant","message":{"content":[{"type":"tool_use","id":"t1","name":"Bash","input":{"command":"echo hi","description":"Print hi"}}]},"parent_tool_use_id":null}"#;
        assert_eq!(p.line(tool), [Item::Tool { title: "Bash: Print hi".into(), detail: "echo hi".into() }]);
        let out = r#"{"type":"user","message":{"content":[{"tool_use_id":"t1","type":"tool_result","content":"hi","is_error":false}]}}"#;
        assert_eq!(p.line(out), [Item::Output { of: "Bash: Print hi".into(), text: "hi".into(), failed: false }]);
        let limit = r#"{"type":"rate_limit_event","rate_limit_info":{"status":"allowed","rateLimitType":"seven_day","unifiedWindows":{"seven_day":{"utilization":0.67,"resetsAt":9,"status":"allowed"}}}}"#;
        assert_eq!(
            p.line(limit),
            [Item::Limits(vec![Window { name: "seven_day".into(), used: 0.67, resets_at: 9, blocked: false }])]
        );
    }

    #[test]
    fn hides_own_tools_and_subagents() {
        let mut p = Parser::default();
        let own = r#"{"type":"assistant","message":{"content":[{"type":"tool_use","id":"t2","name":"mcp__dibs__finish","input":{"text":"x"}}]}}"#;
        assert!(p.line(own).is_empty());
        let out = r#"{"type":"user","message":{"content":[{"tool_use_id":"t2","type":"tool_result","content":"ok"}]}}"#;
        assert!(p.line(out).is_empty());
        assert!(p.line(r#"{"type":"assistant","parent_tool_use_id":"t9","message":{"content":[{"type":"text","text":"hi"}]}}"#).is_empty());
        assert!(p.line("not json").is_empty());
    }
}
