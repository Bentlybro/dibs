//! Cards for you to try yourself, such as how something feels in a headset.
//! They wait under Needs you as long as you like and hold nothing up.

use rusqlite::params;

use super::Store;
use crate::{Card, EventKind, time::now};

impl Store {
    /// Put the ones whose work is finished under Needs you.
    pub fn offer_try_outs(&self) -> anyhow::Result<()> {
        // Look first: this runs all the time, and a write would hold up others.
        let mut q = self.db.prepare(
            "SELECT id FROM cards WHERE try_out=1 AND status='todo' AND NOT EXISTS (
                 SELECT 1 FROM card_deps JOIN cards AS need ON need.id = needs_id
                 WHERE card_id = cards.id AND need.status NOT IN ('done','archived'))",
        )?;
        let ready: Vec<i64> = q.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
        for id in ready {
            let n = self.db.execute(
                "UPDATE cards SET status='needs_you', reason=NULL, updated=?2 WHERE id=?1 AND status='todo' AND try_out=1",
                params![id, now()],
            )?;
            if n == 1 {
                self.log(id, EventKind::Board, "board", "Ready for you to try", "")?;
            }
        }
        Ok(())
    }

    /// What you ran into goes to the planner, who makes cards of it. The card
    /// stays, so you can go on trying.
    pub(super) fn report_problem(&self, card: &Card, text: &str) -> anyhow::Result<()> {
        let tx = self.db.unchecked_transaction()?;
        self.log(card.id, EventKind::You, "you", "You reported a problem", text)?;
        self.tell_planner(card.project_id, &format!("**Trying out #{}: {}**\n{text}", card.id, card.title), &[])?;
        tx.commit()?;
        Ok(())
    }

    /// A card that became one of these holds nothing up any more.
    pub(super) fn free_waiting(&self, id: i64) -> anyhow::Result<()> {
        self.db.execute("DELETE FROM card_deps WHERE needs_id=?1", [id])?;
        Ok(())
    }
}
