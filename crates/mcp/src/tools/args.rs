use anyhow::Context;
use serde::de::DeserializeOwned;
use serde_json::Value;

/// Read a tool's arguments into its own type.
pub fn parse<T: DeserializeOwned>(args: &Value) -> anyhow::Result<T> {
    let args = if args.is_null() { serde_json::json!({}) } else { args.clone() };
    serde_json::from_value(args).context("those arguments don't fit this tool")
}
