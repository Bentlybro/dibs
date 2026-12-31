//! What really happened on the board, written into the planner chat by dibs
//! itself. The planner's own words are only its words.

use rusqlite::{OptionalExtension, params};

use super::Store;
use crate::{Card, Speaker};

/// The heads of receipts about new cards.
const ADDED: [&str; 3] = ["Added to Todo", "Added to Ideas", "Added for you to try"];

impl Store {
    /// The first line says what was done, then one line a card. More of the
    /// same goes on the same receipt.
    pub fn receipt(&self, project: i64, what: &str, cards: &[Card]) -> anyhow::Result<()> {
        let rows: Vec<_> = cards.iter().map(|c| format!("- #{} {}", c.id, c.title)).collect();
        let rows = rows.join("\n");
        let last: Option<(i64, String, String)> = self
            .db
            .query_row("SELECT id, who, text FROM chat WHERE project_id=?1 ORDER BY id DESC LIMIT 1", [project], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })
            .optional()?;
        match last {
            Some((id, who, text)) if who == Speaker::Board.key() && text.lines().next() == Some(what) => {
                self.db.execute("UPDATE chat SET text = text || ?2 WHERE id=?1", params![id, format!("\n{rows}")])?;
                Ok(())
            }
            _ => self.planner_line(project, Speaker::Board, &format!("{what}\n{rows}")),
        }
    }

    /// Say that something was turned down, so nobody wonders where it went.
    pub fn refused(&self, project: i64, what: &str, why: &str) -> anyhow::Result<()> {
        let why = why.lines().next().unwrap_or_default();
        self.planner_line(project, Speaker::Board, &format!("{what}\nThe planner was told why, so it can try again. {why}"))
    }

    /// Once the planner is done: how many cards your last message led to.
    pub fn planner_finished(&self, project: i64) -> anyhow::Result<()> {
        let chat = self.chat(project)?;
        let since = chat.iter().rev().take_while(|l| l.who != Speaker::You).filter(|l| l.who == Speaker::Board);
        let mut counts = [0; 3];
        for line in since {
            let mut lines = line.text.lines();
            if let Some(i) = lines.next().and_then(|head| ADDED.iter().position(|a| *a == head)) {
                counts[i] += lines.count();
            }
        }
        match counts {
            [0, 0, 0] => Ok(()),
            [todo, ideas, tries] => {
                let total = todo + ideas + tries;
                let word = if total == 1 { "card" } else { "cards" };
                let tries = if tries > 0 { format!(", {tries} for you to try") } else { String::new() };
                let text = format!("Planner finished\n{total} {word} added: {todo} in Todo, {ideas} in Ideas{tries}. No more are coming.");
                self.planner_line(project, Speaker::Board, &text)
            }
        }
    }
}
