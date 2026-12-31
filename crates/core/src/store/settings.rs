use rusqlite::{OptionalExtension, params};

use super::Store;
use crate::usage::{Usage, Window};

impl Store {
    pub fn setting(&self, key: &str) -> anyhow::Result<Option<String>> {
        Ok(self.db.query_row("SELECT value FROM settings WHERE key=?1", [key], |r| r.get(0)).optional()?)
    }

    pub fn set_setting(&self, key: &str, value: &str) -> anyhow::Result<()> {
        self.db.execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value=?2",
            params![key, value],
        )?;
        Ok(())
    }

    /// Stop starting cards once this much of a Claude limit is used.
    pub fn pause_at(&self) -> i64 {
        self.setting("pause_at").ok().flatten().and_then(|v| v.parse().ok()).unwrap_or(90)
    }

    pub fn usage(&self) -> Usage {
        self.setting("usage").ok().flatten().and_then(|v| serde_json::from_str(&v).ok()).unwrap_or_default()
    }

    pub fn record_usage(&self, windows: Vec<Window>) -> anyhow::Result<()> {
        let before = self.usage();
        let mut usage = before.clone();
        windows.into_iter().for_each(|w| usage.merge(w));
        if usage != before {
            self.set_setting("usage", &serde_json::to_string(&usage)?)?;
        }
        Ok(())
    }
}
