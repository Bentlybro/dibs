//! How cards move. Each function is one step, and checks the card is still
//! where the caller thinks it is, because several programs share the board.

use anyhow::ensure;
use rusqlite::params;

use super::Store;
use crate::{Card, EventKind, NeedsReason, Report, Status, git::Worktree, time::now};

impl Store {
    /// Move a card nobody has started between Ideas and Todo, or archive it.
    pub fn move_unstarted(&self, id: i64, to: Status, who: &str) -> anyhow::Result<()> {
        ensure!(matches!(to, Status::Idea | Status::Todo | Status::Archived), "Only the board moves cards to {}.", to.label());
        let n = self.db.execute(
            "UPDATE cards SET status=?2, updated=?3 WHERE id=?1 AND status IN ('idea','todo') AND status<>?2",
            params![id, to.key(), now()],
        )?;
        if n == 1 {
            return self.log(id, EventKind::Board, who, &format!("Moved to {}", to.label()), "");
        }
        let at = self.card(id)?.status;
        ensure!(at == to, "Card {id} is in {}, so it can't move to {}.", at.label(), to.label());
        Ok(())
    }

    /// Move or archive several cards. One that can't move holds back no other.
    pub fn move_together(&self, ids: &[i64], to: Status) -> anyhow::Result<()> {
        let mut problem = Ok(());
        for id in ids {
            let moved = self.card(*id).and_then(|c| match (c.status, to) {
                (Status::Done, Status::Archived) => self.archive_done(*id),
                (Status::Done, _) => Ok(()),
                _ => self.move_unstarted(*id, to, "you"),
            });
            problem = problem.and(moved);
        }
        problem
    }

    pub fn archive_done(&self, id: i64) -> anyhow::Result<()> {
        self.db.execute("UPDATE cards SET status='archived', updated=?2 WHERE id=?1 AND status='done'", params![id, now()])?;
        Ok(())
    }

    /// Todo -> Doing. False if something else got there first.
    pub fn claim(&self, id: i64) -> anyhow::Result<bool> {
        let n = self.db.execute(
            "UPDATE cards SET status='doing', phase='work', reason=NULL, updated=?2 WHERE id=?1 AND status='todo' AND try_out=0",
            params![id, now()],
        )?;
        Ok(n == 1)
    }

    pub fn set_worktree(&self, id: i64, w: &Worktree) -> anyhow::Result<()> {
        self.db.execute(
            "UPDATE cards SET branch=?2, worktree=?3, base_commit=?4 WHERE id=?1",
            params![id, w.branch, w.path.to_string_lossy(), w.base_commit],
        )?;
        Ok(())
    }

    pub fn clear_worktree(&self, id: i64) -> anyhow::Result<()> {
        self.db.execute("UPDATE cards SET worktree=NULL WHERE id=?1", [id])?;
        Ok(())
    }

    /// Clear what the last run said, just before a new run starts.
    pub fn begin_run(&self, id: i64) -> anyhow::Result<()> {
        self.db.execute("UPDATE cards SET report_kind=NULL, report_text=NULL, updated=?2 WHERE id=?1", params![id, now()])?;
        Ok(())
    }

    /// Claude has opened the worker's session, so from now on we resume it.
    pub fn session_started(&self, id: i64, session: &str) -> anyhow::Result<()> {
        self.db.execute("UPDATE cards SET session_id=?2, next_prompt=NULL WHERE id=?1", params![id, session])?;
        Ok(())
    }

    pub fn forget_session(&self, id: i64) -> anyhow::Result<()> {
        self.db.execute("UPDATE cards SET session_id=NULL WHERE id=?1", [id])?;
        Ok(())
    }

    /// Called by the agent's own tools.
    pub fn report(&self, id: i64, report: &Report) -> anyhow::Result<()> {
        let (kind, text) = report.parts();
        ensure!(!text.trim().is_empty(), "Say something about it; the text is empty.");
        let n = self.db.execute(
            "UPDATE cards SET report_kind=?2, report_text=?3, updated=?4 WHERE id=?1 AND status='doing'",
            params![id, kind, text.trim(), now()],
        )?;
        ensure!(n == 1, "Card {id} is not being worked on.");
        Ok(())
    }

    /// The builder is done; next a checker looks at it.
    pub fn to_check(&self, id: i64, summary: &str, base: Option<&str>, head: Option<&str>) -> anyhow::Result<()> {
        self.db.execute(
            "UPDATE cards SET phase='check', summary=?2, base_commit=coalesce(?3, base_commit), head_commit=?4,
             check_notes='', nudges=0, updated=?5 WHERE id=?1 AND status='doing'",
            params![id, summary, base, head, now()],
        )?;
        Ok(())
    }

    pub fn set_lines(&self, id: i64, (added, removed): (i64, i64)) -> anyhow::Result<()> {
        self.db.execute("UPDATE cards SET lines_added=?2, lines_removed=?3 WHERE id=?1", params![id, added, removed])?;
        Ok(())
    }

    /// Back to the builder with a message. Used for nudges, failed checks,
    /// merge conflicts and your replies.
    pub fn to_worker(&self, id: i64, message: &str) -> anyhow::Result<()> {
        self.db.execute(
            "UPDATE cards SET status='doing', phase='work', reason=NULL, next_prompt=?2, head_commit=NULL, updated=?3 WHERE id=?1",
            params![id, message, now()],
        )?;
        Ok(())
    }

    pub fn to_you(&self, id: i64, reason: NeedsReason, text: &str) -> anyhow::Result<()> {
        // A finished card keeps the builder's summary; other reasons show their own text.
        let summary = (reason != NeedsReason::Review).then_some(text);
        self.db.execute(
            "UPDATE cards SET status='needs_you', held=0, reason=?2, summary=coalesce(?3, summary), updated=?4
             WHERE id=?1 AND status='doing'",
            params![id, reason.key(), summary, now()],
        )?;
        Ok(())
    }

    pub fn set_merge_problem(&self, id: i64, text: &str) -> anyhow::Result<()> {
        self.db.execute("UPDATE cards SET merge_problem=?2 WHERE id=?1", params![id, text])?;
        Ok(())
    }

    pub fn set_check_notes(&self, id: i64, notes: &str) -> anyhow::Result<()> {
        self.db.execute("UPDATE cards SET check_notes=?2 WHERE id=?1", params![id, notes])?;
        Ok(())
    }

    pub fn count_nudge(&self, id: i64, wait_secs: i64) -> anyhow::Result<()> {
        self.db.execute("UPDATE cards SET nudges=nudges+1, retry_at=?2 WHERE id=?1", params![id, now() + wait_secs])?;
        Ok(())
    }

    pub fn count_bounce(&self, id: i64) -> anyhow::Result<()> {
        self.db.execute("UPDATE cards SET bounces=bounces+1 WHERE id=?1", [id])?;
        Ok(())
    }

    /// Your message to a card that needs you: an answer, or changes you want.
    pub fn reply(&self, id: i64, text: &str) -> anyhow::Result<()> {
        ensure!(!text.trim().is_empty(), "Write a message first.");
        let card = self.card(id)?;
        ensure!(card.status == Status::NeedsYou, "Card {id} isn't waiting for you.");
        if card.try_out {
            return self.report_problem(&card, text.trim());
        }
        let tx = self.db.unchecked_transaction()?;
        self.db.execute("UPDATE cards SET nudges=0, bounces=0, retry_at=0 WHERE id=?1", [id])?;
        self.to_worker(id, text.trim())?;
        self.log(id, EventKind::You, "you", "You replied", text.trim())?;
        tx.commit()?;
        Ok(())
    }

    pub fn finish(&self, id: i64) -> anyhow::Result<()> {
        self.db.execute(
            "UPDATE cards SET status='done', reason=NULL, updated=?2 WHERE id=?1 AND status IN ('needs_you','doing')",
            params![id, now()],
        )?;
        Ok(())
    }

    /// Todo and Doing cards of running projects, for the scheduler.
    pub fn runnable(&self) -> anyhow::Result<Vec<Card>> {
        let mut out = Vec::new();
        for p in self.projects()?.into_iter().filter(|p| p.running) {
            let cards = self.cards(p.id)?;
            let waiting = |c: &Card| {
                c.depends_on.iter().any(|d| cards.iter().any(|x| x.id == *d && x.status != Status::Done))
            };
            // Cards already under way go first so work gets finished.
            let doing = cards.iter().filter(|c| c.status == Status::Doing && !c.held);
            let todo = cards.iter().filter(|c| c.status == Status::Todo && !c.try_out && !waiting(c));
            out.extend(doing.chain(todo).filter(|c| c.retry_at <= now()).cloned());
        }
        Ok(out)
    }
}
