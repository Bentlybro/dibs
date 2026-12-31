//! Follows what Claude is writing before it is finished. Filing many cards is
//! one long tool call, and without this it looks stuck.

use dibs_core::steps;
use serde_json::Value;

/// Starts the title of each card in the call being written.
const CARD: &str = "\"title\"";

#[derive(Default)]
pub struct Drafting {
    tool: String,
    cards: usize,
    /// The end of what was written, in case a title is cut in half.
    tail: String,
}

impl Drafting {
    /// What to show now, if this changed it.
    pub fn event(&mut self, e: &Value) -> Option<String> {
        match e["type"].as_str()? {
            "content_block_start" => {
                *self = Self::default();
                let block = &e["content_block"];
                match block["type"].as_str()? {
                    "tool_use" => self.tool = block["name"].as_str()?.into(),
                    "text" => return Some("Writing the answer".into()),
                    "thinking" => return Some("Thinking".into()),
                    _ => return None,
                }
                Some(self.words())
            }
            "content_block_delta" if self.tool.ends_with("__add_cards") => {
                self.tail.push_str(e["delta"]["partial_json"].as_str()?);
                let before = self.cards;
                while let Some(at) = self.tail.find(CARD) {
                    self.cards += 1;
                    self.tail.drain(..at + CARD.len());
                }
                if let Some((keep, _)) = self.tail.char_indices().rev().nth(CARD.len() - 1) {
                    self.tail.drain(..keep);
                }
                (self.cards != before).then(|| self.words())
            }
            _ => None,
        }
    }

    fn words(&self) -> String {
        match (self.tool.strip_prefix("mcp__dibs__"), self.cards) {
            (Some("add_cards"), 0) => "Writing cards".into(),
            (Some("add_cards"), n) => format!("Writing cards, on number {n}"),
            (Some("list_cards" | "read_card"), _) => "Looking at the board".into(),
            (Some(_), _) => "Updating the board".into(),
            (None, _) if self.tool == "ToolSearch" => "Thinking".into(),
            (None, _) => steps::plain(&self.tool).what,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn counts_cards_as_they_are_written() {
        let mut d = Drafting::default();
        let start = json!({"type":"content_block_start","content_block":{"type":"tool_use","name":"mcp__dibs__add_cards","input":{}}});
        assert_eq!(d.event(&start).as_deref(), Some("Writing cards"));
        let mut write = |s: &str| d.event(&json!({"type":"content_block_delta","delta":{"type":"input_json_delta","partial_json":s}}));
        assert_eq!(write("{\"cards\":[{\"title\":\"One\",\"bo").as_deref(), Some("Writing cards, on number 1"));
        assert_eq!(write("dy\":\"caf\u{e9} \\\"title\\\"\"},{\"tit"), None);
        assert_eq!(write("le\":\"Two\"").as_deref(), Some("Writing cards, on number 2"));
    }
}
