//! Reading, adding and editing cards. Moving them is in `flow`.

use anyhow::{bail, ensure};
use rusqlite::{Row, params};

use super::Store;
use crate::{Card, CardEdit, EventKind, NeedsReason, NewCard, Phase, Report, Status, images, time::now};

const SELECT: &str = "SELECT id, project_id, title, body, done_when, priority, status, phase, reason, uses,
    session_id, next_prompt, report_kind, report_text, summary, check_notes, branch, worktree, base_commit,
    head_commit, nudges, bounces, retry_at, created, updated,
    (SELECT group_concat(needs_id) FROM card_deps WHERE card_id = cards.id), lines_added, lines_removed,
    images, held, in_place, merge_problem, said, guides, background, try_out
    FROM cards";

fn read(r: &Row) -> rusqlite::Result<Card> {
    let split = |s: String| s.split(',').filter(|x| !x.is_empty()).map(str::to_string).collect::<Vec<_>>();
    let report = match (r.get::<_, Option<String>>(12)?, r.get::<_, Option<String>>(13)?) {
        (Some(k), Some(t)) => Report::from_parts(&k, t),
        _ => None,
    };
    Ok(Card {
        id: r.get(0)?,
        project_id: r.get(1)?,
        title: r.get(2)?,
        body: r.get(3)?,
        done_when: r.get(4)?,
        priority: r.get(5)?,
        status: Status::parse(&r.get::<_, String>(6)?).unwrap_or(Status::Idea),
        phase: Phase::parse(&r.get::<_, String>(7)?),
        reason: r.get::<_, Option<String>>(8)?.and_then(|s| NeedsReason::parse(&s)),
        uses: split(r.get(9)?),
        session_id: r.get(10)?,
        next_prompt: r.get(11)?,
        report,
        summary: r.get(14)?,
        check_notes: r.get(15)?,
        branch: r.get(16)?,
        worktree: r.get(17)?,
        base_commit: r.get(18)?,
        head_commit: r.get(19)?,
        nudges: r.get(20)?,
        bounces: r.get(21)?,
        retry_at: r.get(22)?,
        created: r.get(23)?,
        updated: r.get(24)?,
        depends_on: split(r.get::<_, Option<String>>(25)?.unwrap_or_default())
            .iter()
            .filter_map(|s| s.parse().ok())
            .collect(),
        lines_added: r.get(26)?,
        lines_removed: r.get(27)?,
        images: images::unpack(&r.get::<_, String>(28)?),
        held: r.get(29)?,
        in_place: r.get(30)?,
        merge_problem: r.get(31)?,
        said: r.get(32)?,
        guides: images::unpack(&r.get::<_, String>(33)?),
        background: r.get(34)?,
        try_out: r.get(35)?,
    })
}

fn tidy_uses(uses: &[String]) -> String {
    let mut v: Vec<String> = uses.iter().map(|s| s.replace(',', " ").trim().to_lowercase()).filter(|s| !s.is_empty()).collect();
    v.sort();
    v.dedup();
    v.join(",")
}

impl Store {
    pub fn card(&self, id: i64) -> anyhow::Result<Card> {
        match self.db.query_row(&format!("{SELECT} WHERE id=?1"), [id], read) {
            Err(rusqlite::Error::QueryReturnedNoRows) => bail!("There is no card {id}."),
            other => Ok(other?),
        }
    }

    /// Every card that is not archived, in the order workers would take them.
    /// Things for you to try come last: nothing waits for those.
    pub fn cards(&self, project: i64) -> anyhow::Result<Vec<Card>> {
        let mut q =
            self.db.prepare(&format!("{SELECT} WHERE project_id=?1 AND status<>'archived' ORDER BY try_out, priority, id"))?;
        Ok(q.query_map([project], read)?.collect::<Result<_, _>>()?)
    }

    pub fn add_card(&self, project: i64, new: &NewCard, who: &str) -> anyhow::Result<Card> {
        let tx = self.db.unchecked_transaction()?;
        let id = self.insert_card(project, new, who)?;
        tx.commit()?;
        self.card(id)
    }

    /// Add several cards or none. Each comes with the positions of earlier
    /// cards in the same list that it waits for.
    pub fn add_cards(&self, project: i64, new: &[(NewCard, Vec<usize>)], who: &str) -> anyhow::Result<Vec<Card>> {
        let tx = self.db.unchecked_transaction()?;
        let mut ids: Vec<i64> = Vec::new();
        for (card, after) in new {
            let mut card = card.clone();
            card.depends_on.extend(after.iter().filter_map(|&i| ids.get(i)));
            ids.push(self.insert_card(project, &card, who)?);
        }
        tx.commit()?;
        ids.into_iter().map(|id| self.card(id)).collect()
    }

    fn insert_card(&self, project: i64, new: &NewCard, who: &str) -> anyhow::Result<i64> {
        ensure!(!new.title.trim().is_empty(), "A card needs a title.");
        let status = if new.ready { Status::Todo } else { Status::Idea };
        self.db.execute(
            "INSERT INTO cards (project_id, title, body, done_when, priority, status, uses, created, updated, images, said, guides, background, try_out)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?8, ?9, ?10, ?11, ?12, ?13)",
            params![
                project,
                new.title.trim(),
                new.body.trim(),
                new.done_when.trim(),
                new.priority.unwrap_or(2).clamp(1, 3),
                status.key(),
                tidy_uses(&new.uses),
                now(),
                images::pack(&new.images),
                new.said.trim(),
                images::pack(&new.guides),
                new.background.trim(),
                new.try_out
            ],
        )?;
        let id = self.db.last_insert_rowid();
        self.set_deps(id, project, &new.depends_on)?;
        self.log(id, EventKind::Board, who, &format!("Added to {}", status.label()), "")?;
        Ok(id)
    }

    /// For a card already under way whose job changed.
    pub fn retitle(&self, id: i64, title: &str) -> anyhow::Result<()> {
        self.db.execute("UPDATE cards SET title=?2, updated=?3 WHERE id=?1", params![id, title.trim(), now()])?;
        Ok(())
    }

    pub fn edit_card(&self, id: i64, edit: &CardEdit) -> anyhow::Result<Card> {
        let card = self.card(id)?;
        let showing = card.try_out && card.status == Status::NeedsYou;
        ensure!(
            showing || matches!(card.status, Status::Idea | Status::Todo),
            "Card {id} has already been started. Send a message on the card, or add a new card."
        );
        ensure!(
            !showing || (edit.depends_on.is_none() && edit.try_out != Some(false)),
            "The person is trying card {id} right now, so only its words can change. For another go after a fix, add a new try_out card that depends on the fix."
        );
        let try_out = edit.try_out.unwrap_or(card.try_out);
        let title = edit.title.as_deref().unwrap_or(&card.title).trim();
        ensure!(!title.is_empty(), "A card needs a title.");
        let tx = self.db.unchecked_transaction()?;
        tx.execute(
            "UPDATE cards SET title=?2, body=?3, done_when=?4, priority=?5, uses=?6, updated=?7, images=?8, guides=?9, background=?10, try_out=?11 WHERE id=?1",
            params![
                id,
                title,
                edit.body.as_deref().unwrap_or(&card.body).trim(),
                edit.done_when.as_deref().unwrap_or(&card.done_when).trim(),
                edit.priority.unwrap_or(card.priority).clamp(1, 3),
                tidy_uses(edit.uses.as_ref().unwrap_or(&card.uses)),
                now(),
                images::pack(edit.images.as_ref().unwrap_or(&card.images)),
                images::pack(edit.guides.as_ref().unwrap_or(&card.guides)),
                edit.background.as_deref().unwrap_or(&card.background).trim(),
                try_out
            ],
        )?;
        if try_out {
            self.free_waiting(id)?;
        }
        if let Some(deps) = &edit.depends_on {
            self.set_deps(id, card.project_id, deps)?;
        }
        tx.commit()?;
        self.card(id)
    }

    fn set_deps(&self, id: i64, project: i64, deps: &[i64]) -> anyhow::Result<()> {
        self.db.execute("DELETE FROM card_deps WHERE card_id=?1", [id])?;
        for &d in deps {
            let needed = self.card(d)?;
            ensure!(needed.project_id == project, "Card {d} belongs to another project.");
            ensure!(!needed.try_out, "Card {d} is for the person to try, and no card waits for one of those. Leave it out.");
            ensure!(!self.reaches(d, id)?, "Card {d} already waits on card {id}, so neither could start.");
            self.db.execute("INSERT OR IGNORE INTO card_deps (card_id, needs_id) VALUES (?1, ?2)", [id, d])?;
        }
        Ok(())
    }

    /// Does `from` wait on `to`, directly or through other cards?
    fn reaches(&self, from: i64, to: i64) -> anyhow::Result<bool> {
        Ok(self.db.query_row(
            "WITH RECURSIVE r(id) AS (SELECT ?1 UNION SELECT needs_id FROM card_deps JOIN r ON card_id = r.id)
             SELECT EXISTS (SELECT 1 FROM r WHERE id = ?2)",
            [from, to],
            |r| r.get(0),
        )?)
    }
}
