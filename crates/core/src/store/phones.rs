//! Phones paired with this board. Only a hash of each phone's key is kept.

use rusqlite::{OptionalExtension, params};

use super::Store;
use crate::{Phone, time::now};

/// A phone may resend something this long after it first tried.
const REMEMBER: i64 = 60 * 86_400;

impl Store {
    pub fn add_phone(&self, name: &str, token_hash: &str) -> anyhow::Result<()> {
        self.db.execute(
            "INSERT INTO phones (name, token_hash, last_seen) VALUES (?1, ?2, ?3)",
            params![name, token_hash, now()],
        )?;
        Ok(())
    }

    pub fn phones(&self) -> anyhow::Result<Vec<Phone>> {
        let mut q = self.db.prepare("SELECT id, name, last_seen FROM phones ORDER BY id")?;
        let rows = q.query_map([], |r| Ok(Phone { id: r.get(0)?, name: r.get(1)?, last_seen: r.get(2)? }))?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn forget_phone(&self, id: i64) -> anyhow::Result<()> {
        self.db.execute("DELETE FROM phones WHERE id=?1", [id])?;
        Ok(())
    }

    /// Is this a paired phone? Notes when it was last here, to the minute.
    pub fn phone_is_known(&self, token_hash: &str) -> anyhow::Result<bool> {
        let seen: Option<i64> =
            self.db.query_row("SELECT last_seen FROM phones WHERE token_hash=?1", [token_hash], |r| r.get(0)).optional()?;
        if seen.is_some_and(|t| now() - t >= 60) {
            self.db.execute("UPDATE phones SET last_seen=?2 WHERE token_hash=?1", params![token_hash, now()])?;
        }
        Ok(seen.is_some())
    }

    /// Has this request been done already? A phone that loses its connection
    /// before the answer arrives sends the same request again.
    pub fn request_is_done(&self, key: &str) -> anyhow::Result<bool> {
        Ok(self.db.query_row("SELECT EXISTS (SELECT 1 FROM phone_requests WHERE key=?1)", [key], |r| r.get(0))?)
    }

    pub fn request_done(&self, key: &str) -> anyhow::Result<()> {
        self.db.execute("DELETE FROM phone_requests WHERE ts<?1", [now() - REMEMBER])?;
        self.db.execute("INSERT OR IGNORE INTO phone_requests (key, ts) VALUES (?1, ?2)", params![key, now()])?;
        Ok(())
    }
}
