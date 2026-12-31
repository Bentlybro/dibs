use std::collections::HashMap;

use rusqlite::params;

use super::Store;
use crate::{Event, EventKind, steps, time::now};

/// Long tool output is cut here so the board file stays small.
const MAX_BODY: usize = 20_000;

impl Store {
    pub fn log(&self, card: i64, kind: EventKind, who: &str, title: &str, body: &str) -> anyhow::Result<()> {
        self.db.execute(
            "INSERT INTO events (card_id, ts, kind, who, title, body) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![card, now(), kind.key(), who, title, clip(body)],
        )?;
        Ok(())
    }

    /// Events after `after`, oldest first.
    pub fn events(&self, card: i64, after: i64) -> anyhow::Result<Vec<Event>> {
        let mut q = self.db.prepare(
            "SELECT id, card_id, ts, kind, who, title, body FROM events WHERE card_id=?1 AND id>?2 ORDER BY id",
        )?;
        let rows = q.query_map([card, after], |r| {
            Ok(Event {
                id: r.get(0)?,
                card_id: r.get(1)?,
                ts: r.get(2)?,
                kind: EventKind::parse(&r.get::<_, String>(3)?),
                who: r.get(4)?,
                title: r.get(5)?,
                body: r.get(6)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The last things that went wrong in dibs, newest first: when, what and
    /// why. What Claude's own tools ran into is left out.
    pub fn troubles(&self, most: i64) -> anyhow::Result<Vec<(i64, String, String)>> {
        let mut q = self.db.prepare("SELECT ts, title, body FROM events WHERE kind='error' AND who='board' ORDER BY id DESC LIMIT ?1")?;
        Ok(q.query_map([most], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<Result<_, _>>()?)
    }

    /// What the agent on each card in Doing is up to this moment.
    pub fn latest_steps(&self, project: i64) -> anyhow::Result<HashMap<i64, String>> {
        let mut q = self.db.prepare(
            "SELECT e.card_id, e.kind, e.title FROM events e WHERE e.id IN (
                 SELECT max(e.id) FROM events e JOIN cards c ON c.id = e.card_id
                 WHERE c.project_id = ?1 AND c.status = 'doing' GROUP BY e.card_id)",
        )?;
        let rows = q.query_map([project], |r| {
            Ok((r.get(0)?, steps::now(EventKind::parse(&r.get::<_, String>(1)?), &r.get::<_, String>(2)?)))
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    /// The newest progress note on each card being worked on.
    pub fn latest_notes(&self, project: i64) -> anyhow::Result<HashMap<i64, String>> {
        let mut q = self.db.prepare(
            "SELECT e.card_id, e.title FROM events e WHERE e.id IN (
                 SELECT max(e.id) FROM events e JOIN cards c ON c.id = e.card_id
                 WHERE c.project_id = ?1 AND c.status = 'doing' AND e.kind = 'note' GROUP BY e.card_id)",
        )?;
        Ok(q.query_map([project], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<Result<_, _>>()?)
    }
}

fn clip(s: &str) -> String {
    match s.char_indices().nth(MAX_BODY) {
        Some((at, _)) => format!("{}\n[cut, {} more bytes]", &s[..at], s.len() - at),
        None => s.to_string(),
    }
}
