//! The planner chat. Your messages wait here until the planner is free.

use rusqlite::params;

use super::Store;
use crate::{ChatLine, Speaker, images, time::now};

/// How far back the window shows.
const SHOWN: i64 = 200;

impl Store {
    pub fn chat(&self, project: i64) -> anyhow::Result<Vec<ChatLine>> {
        let mut q = self.db.prepare(
            "SELECT id, ts, who, text, images, sent FROM
                 (SELECT * FROM chat WHERE project_id=?1 ORDER BY id DESC LIMIT ?2) ORDER BY id",
        )?;
        let rows = q.query_map([project, SHOWN], |r| {
            Ok(ChatLine {
                id: r.get(0)?,
                ts: r.get(1)?,
                who: Speaker::parse(&r.get::<_, String>(2)?),
                text: r.get(3)?,
                images: images::unpack(&r.get::<_, String>(4)?),
                sent: r.get(5)?,
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn tell_planner(&self, project: i64, text: &str, pictures: &[String]) -> anyhow::Result<()> {
        self.add_line(project, Speaker::You, text, pictures, false)
    }

    pub fn planner_line(&self, project: i64, who: Speaker, text: &str) -> anyhow::Result<()> {
        self.add_line(project, who, text, &[], true)
    }

    fn add_line(&self, project: i64, who: Speaker, text: &str, pictures: &[String], sent: bool) -> anyhow::Result<()> {
        self.db.execute(
            "INSERT INTO chat (project_id, ts, who, text, images, sent) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![project, now(), who.key(), text.trim(), images::pack(pictures), sent],
        )?;
        Ok(())
    }

    /// What the planner is answering now: your latest messages in a row.
    pub fn being_answered(&self, project: i64) -> anyhow::Result<Vec<ChatLine>> {
        let seen: Vec<_> = self.chat(project)?.into_iter().filter(|l| l.sent).collect();
        let mut last: Vec<_> =
            seen.into_iter().rev().skip_while(|l| l.who != Speaker::You).take_while(|l| l.who == Speaker::You).collect();
        last.reverse();
        Ok(last)
    }

    /// Projects with a message the planner has not seen.
    pub fn planners_wanted(&self) -> anyhow::Result<Vec<i64>> {
        let mut q = self.db.prepare("SELECT DISTINCT project_id FROM chat WHERE sent=0")?;
        Ok(q.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?)
    }

    /// Everything up to `last` has reached the planner.
    pub fn mark_sent(&self, project: i64, last: i64) -> anyhow::Result<()> {
        self.db.execute("UPDATE chat SET sent=1 WHERE project_id=?1 AND id<=?2", [project, last])?;
        Ok(())
    }

    /// After a crash: own up to replies that were cut off, so you know to ask
    /// again. Call this only while no planner is running.
    pub fn note_lost_replies(&self) -> anyhow::Result<()> {
        let mut q = self.db.prepare(
            "SELECT project_id FROM chat WHERE id IN (SELECT max(id) FROM chat GROUP BY project_id)
                 AND who='you' AND sent=1",
        )?;
        let lost: Vec<i64> = q.query_map([], |r| r.get(0))?.collect::<Result<_, _>>()?;
        for project in lost {
            self.planner_line(project, Speaker::Problem, "dibs stopped before the planner was done. Tell it to carry on.")?;
        }
        Ok(())
    }

    pub fn set_planner_session(&self, project: i64, session: Option<&str>, fork: bool) -> anyhow::Result<()> {
        self.db.execute(
            "UPDATE projects SET planner_session=?2, planner_fork=?3 WHERE id=?1",
            params![project, session, fork],
        )?;
        Ok(())
    }

    /// Clear the chat and carry on in `session`, or in a new one.
    pub fn restart_chat(&self, project: i64, session: Option<&str>) -> anyhow::Result<()> {
        let tx = self.db.unchecked_transaction()?;
        self.db.execute("DELETE FROM chat WHERE project_id=?1", [project])?;
        self.set_planner_session(project, session, session.is_some())?;
        tx.commit()?;
        Ok(())
    }
}
