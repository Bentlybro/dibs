//! Cards that one of your own Claude sessions does itself, in the project
//! folder, instead of a worker.

use anyhow::ensure;
use rusqlite::params;

use super::Store;
use crate::{EventKind, Status, time::now};

const WHO: &str = "session";

impl Store {
    /// Take a Todo card, or take back one of these that came back to you.
    pub fn take(&self, id: i64) -> anyhow::Result<()> {
        let card = self.card(id)?;
        ensure!(!card.try_out, "Card {id} is for the person to try. Leave it to them.");
        for d in &card.depends_on {
            let status = self.card(*d)?.status;
            ensure!(matches!(status, Status::Done | Status::Archived), "Card {id} has to wait for card {d}, which is in {}.", status.label());
        }
        let n = self.db.execute(
            "UPDATE cards SET status='doing', phase='work', reason=NULL, report_kind=NULL, report_text=NULL,
                 held=1, in_place=1, updated=?2
             WHERE id=?1 AND (status='todo' OR (status='needs_you' AND in_place=1))",
            params![id, now()],
        )?;
        ensure!(n == 1, "Card {id} is in {}, so you can't take it.", card.status.label());
        self.log(id, EventKind::Board, WHO, "Taken by your Claude session", "")
    }

    /// Hand a taken card to the checker.
    pub fn hand_in(&self, id: i64, summary: &str) -> anyhow::Result<()> {
        ensure!(!summary.trim().is_empty(), "Say what you did and how you tested it.");
        let n = self.db.execute(
            "UPDATE cards SET held=0, phase='check', summary=?2, check_notes='', nudges=0, bounces=0, updated=?3
             WHERE id=?1 AND status='doing' AND held=1",
            params![id, summary.trim(), now()],
        )?;
        ensure!(n == 1, "Card {id} isn't one you took.");
        self.log(id, EventKind::Note, WHO, "Handed in", summary.trim())
    }

    /// Put a taken card back in Todo for the workers.
    pub fn give_back(&self, id: i64) -> anyhow::Result<()> {
        let n = self.db.execute(
            "UPDATE cards SET held=0, in_place=0, status='todo', updated=?2 WHERE id=?1 AND status='doing' AND held=1",
            params![id, now()],
        )?;
        ensure!(n == 1, "Card {id} isn't one you took.");
        self.log(id, EventKind::Board, WHO, "Put back in Todo", "")
    }
}
