//! Questions from the planner that wait under Needs you.

use anyhow::ensure;
use rusqlite::params;

use super::Store;
use crate::{Question, Speaker, time::now};

const LONGEST: usize = 300;
const LONGEST_CHOICE: usize = 60;
const MOST_CHOICES: usize = 4;
/// More than this at once is a wall again.
const MOST_OPEN: usize = 3;

impl Store {
    /// The ones still waiting for you, oldest first.
    pub fn questions(&self, project: i64) -> anyhow::Result<Vec<Question>> {
        let mut q =
            self.db.prepare("SELECT id, project_id, ts, text, choices FROM questions WHERE project_id=?1 AND answer IS NULL ORDER BY id")?;
        let rows = q.query_map([project], |r| {
            let choices: String = r.get(4)?;
            Ok(Question {
                id: r.get(0)?,
                project_id: r.get(1)?,
                ts: r.get(2)?,
                text: r.get(3)?,
                choices: choices.lines().map(Into::into).collect(),
            })
        })?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    pub fn ask(&self, project: i64, text: &str, choices: &[String]) -> anyhow::Result<i64> {
        let text = text.trim();
        let choices: Vec<String> = choices.iter().map(|c| c.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|c| !c.is_empty()).collect();
        ensure!(!text.is_empty(), "There is no question in this.");
        ensure!(text.chars().count() <= LONGEST, "Keep the question under {LONGEST} characters. One decision, in plain words.");
        ensure!(choices.len() <= MOST_CHOICES, "At most {MOST_CHOICES} choices.");
        ensure!(choices.iter().all(|c| c.chars().count() <= LONGEST_CHOICE), "Keep each choice under {LONGEST_CHOICE} characters; it goes on a button.");
        let open = self.questions(project)?;
        ensure!(!open.iter().any(|q| q.text == text), "That question is already waiting for the person.");
        ensure!(open.len() < MOST_OPEN, "{MOST_OPEN} questions are waiting already. Go with your best guess and write it on the card.");
        let tx = self.db.unchecked_transaction()?;
        self.db.execute(
            "INSERT INTO questions (project_id, ts, text, choices) VALUES (?1, ?2, ?3, ?4)",
            params![project, now(), text, choices.join("\n")],
        )?;
        let id = self.db.last_insert_rowid();
        self.planner_line(project, Speaker::Board, &format!("Asked you\n{text}"))?;
        tx.commit()?;
        Ok(id)
    }

    /// Your answer goes to the planner as a message from you.
    pub fn answer(&self, id: i64, words: &str) -> anyhow::Result<()> {
        ensure!(!words.trim().is_empty(), "There is no answer in this.");
        let tx = self.db.unchecked_transaction()?;
        let (project, text): (i64, String) =
            self.db.query_row("SELECT project_id, text FROM questions WHERE id=?1", [id], |r| Ok((r.get(0)?, r.get(1)?)))?;
        ensure!(self.close(id, project, words.trim())?, "That question is closed already.");
        self.tell_planner(project, &format!("**{text}**\n{}", words.trim()), &[])?;
        tx.commit()?;
        Ok(())
    }

    /// Answered some other way, or not worth an answer.
    pub fn close_question(&self, id: i64, project: i64) -> anyhow::Result<()> {
        ensure!(self.close(id, project, "")?, "There is no open question {id} here.");
        Ok(())
    }

    fn close(&self, id: i64, project: i64, answer: &str) -> anyhow::Result<bool> {
        let n = self.db.execute("UPDATE questions SET answer=?3 WHERE id=?1 AND project_id=?2 AND answer IS NULL", params![id, project, answer])?;
        Ok(n > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{NewCard, waits_for};

    #[test]
    fn an_answer_reaches_the_planner_once() {
        let dir = std::env::temp_dir().join(format!("dibs-questions-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(&dir.join("board.db")).unwrap();
        let p = store.add_project(&dir).unwrap().id;
        let yes_no = ["Yes".to_string(), " No\n".into()];
        let id = store.ask(p, "Start in the cryo room?", &yes_no).unwrap();
        assert!(store.ask(p, "Start in the cryo room?", &[]).is_err(), "not twice");
        assert_eq!(store.questions(p).unwrap()[0].choices, ["Yes", "No"]);
        store.answer(id, "Yes").unwrap();
        assert!(store.answer(id, "No").is_err() && store.questions(p).unwrap().is_empty());
        let chat = store.chat(p).unwrap();
        assert_eq!((chat.len(), chat[0].who, chat[1].text.as_str()), (2, Speaker::Board, "**Start in the cryo room?**\nYes"));
        assert_eq!(store.planners_wanted().unwrap(), [p]);

        let skipped = store.ask(p, "Louder?", &[]).unwrap();
        assert!(store.close_question(skipped, p + 1).is_err(), "not from another project");
        store.close_question(skipped, p).unwrap();
        assert_eq!(store.chat(p).unwrap().len(), 3, "a skipped question tells the planner nothing");

        // 1, then 2, then 3 which names both, then 4 after 2 and 3.
        let card = |t: &str| NewCard { title: t.into(), ready: true, ..Default::default() };
        let new = [(card("a"), vec![]), (card("b"), vec![0]), (card("c"), vec![0, 1]), (card("d"), vec![0])];
        let made = store.add_cards(p, &new, "you").unwrap();
        let ids: Vec<i64> = made.iter().map(|c| c.id).collect();
        assert_eq!(waits_for(&made[2], &made), [ids[1]]);
        let mut both = made[3].clone();
        both.depends_on = vec![ids[2], ids[0], ids[3]];
        assert_eq!(waits_for(&both, &made), [ids[2], ids[3]], "two that don't wait for each other both stay");
        drop(store);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
