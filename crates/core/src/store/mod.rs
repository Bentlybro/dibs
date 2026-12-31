//! The board's SQLite file. The app, each worker's tools and the CLI all open
//! it at once, so it runs in WAL mode and every change is one transaction.

mod asks;
mod cards;
mod chat;
mod events;
mod flow;
mod held;
mod phones;
mod projects;
mod questions;
mod receipts;
mod schema;
mod settings;
mod try_outs;

use std::{path::Path, time::Duration};

use rusqlite::Connection;

pub struct Store {
    db: Connection,
}

impl Store {
    pub fn open_default() -> anyhow::Result<Self> {
        Self::open(&crate::paths::db_file())
    }

    pub fn open(file: &Path) -> anyhow::Result<Self> {
        if let Some(dir) = file.parent() {
            crate::paths::make_private(dir)?;
        }
        let mut db = Connection::open(file)?;
        db.busy_timeout(Duration::from_secs(10))?;
        db.pragma_update(None, "journal_mode", "WAL")?;
        db.pragma_update(None, "synchronous", "NORMAL")?;
        db.pragma_update(None, "foreign_keys", true)?;
        schema::migrate(&mut db)?;
        Ok(Self { db })
    }

    /// Changes whenever another connection writes, so the UI knows to reload.
    pub fn data_version(&self) -> i64 {
        self.db.query_row("PRAGMA data_version", [], |r| r.get(0)).unwrap_or(0)
    }
}
