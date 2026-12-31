//! JSON-RPC over stdio, one message per line.

use std::io::{BufRead, Write};

use dibs_core::Store;
use serde_json::{Value, json};

use crate::{Role, tools};

const VERSION: &str = "2025-06-18";

pub fn serve(store: &Store, role: Role, input: impl BufRead, mut output: impl Write) -> anyhow::Result<()> {
    for line in input.lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let reply = match serde_json::from_str::<Value>(&line) {
            Ok(msg) => handle(store, role, &msg),
            Err(e) => Some(error(Value::Null, -32700, &e.to_string())),
        };
        if let Some(reply) = reply {
            writeln!(output, "{reply}")?;
            output.flush()?;
        }
    }
    Ok(())
}

/// Notifications have no id and get no answer.
fn handle(store: &Store, role: Role, msg: &Value) -> Option<Value> {
    let id = msg.get("id")?.clone();
    let params = &msg["params"];
    Some(match msg["method"].as_str().unwrap_or_default() {
        "initialize" => {
            let version = params["protocolVersion"].as_str().unwrap_or(VERSION);
            result(id, json!({
                "protocolVersion": version,
                "capabilities": { "tools": {} },
                "serverInfo": { "name": "dibs", "version": env!("CARGO_PKG_VERSION") },
            }))
        }
        "ping" => result(id, json!({})),
        "tools/list" => result(id, json!({ "tools": tools::list(role) })),
        "tools/call" => {
            let name = params["name"].as_str().unwrap_or_default();
            // A tool that fails is a normal result the model can read and fix.
            let (text, failed) = match tools::call(store, role, name, &params["arguments"]) {
                Ok(text) => (text, false),
                Err(e) => (format!("{e:#}"), true),
            };
            result(id, json!({ "content": [{ "type": "text", "text": text }], "isError": failed }))
        }
        other => error(id, -32601, &format!("unknown method {other}")),
    })
}

fn result(id: Value, value: Value) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "result": value })
}

fn error(id: Value, code: i64, message: &str) -> Value {
    json!({ "jsonrpc": "2.0", "id": id, "error": { "code": code, "message": message } })
}
