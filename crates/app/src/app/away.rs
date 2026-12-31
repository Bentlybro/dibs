//! Notices that you were gone for a while, and sums up what happened.

use dibs_core::{Card, NeedsReason, Question, Status, Store, time};

/// Shorter than this is a coffee, not being away.
const AWAY: i64 = 15 * 60;
const SAVE_EVERY: i64 = 60;
/// Survives closing dibs.
const HERE: &str = "last_here";

pub struct Away {
    /// When you last did something in the window.
    here: Option<i64>,
    saved: i64,
    /// On screen until you say you've seen it.
    pub news: Option<Summary>,
}

#[derive(Debug, PartialEq)]
pub struct Summary {
    from: i64,
    pub gone: String,
    pub done: Vec<(i64, String)>,
    questions: usize,
    ready: usize,
    tries: usize,
    stuck: usize,
}

impl Away {
    pub fn new(store: &Store) -> Self {
        Self { here: store.setting(HERE).ok().flatten().and_then(|v| v.parse().ok()), saved: 0, news: None }
    }

    /// You touched the window just now.
    pub fn back<'a>(&mut self, store: &Store, cards: impl Iterator<Item = &'a Card>, questions: impl Iterator<Item = &'a Question>) -> anyhow::Result<()> {
        let now = time::now();
        if let Some(left) = self.here.filter(|h| now - h >= AWAY) {
            // Not read yet from last time: that part still counts.
            let from = self.news.as_ref().map_or(left, |n| n.from);
            self.news = Summary::since(from, cards, questions);
        }
        self.here = Some(now);
        if now - self.saved >= SAVE_EVERY {
            self.saved = now;
            store.set_setting(HERE, &now.to_string())?;
        }
        Ok(())
    }
}

impl Summary {
    /// `None` when nothing happened. What needs you is counted as it is now.
    fn since<'a>(from: i64, cards: impl Iterator<Item = &'a Card>, questions: impl Iterator<Item = &'a Question>) -> Option<Self> {
        let mut s = Self { from, gone: time::since(from), done: Vec::new(), questions: 0, ready: 0, tries: 0, stuck: 0 };
        let mut news = false;
        for c in cards {
            let new = c.updated > from;
            match (c.status, c.reason) {
                (Status::Done, _) if new => s.done.push((c.id, c.title.clone())),
                (Status::NeedsYou, _) if !c.merge_problem.is_empty() => s.stuck += 1,
                (Status::NeedsYou, _) if c.try_out => s.tries += 1,
                (Status::NeedsYou, Some(NeedsReason::Review)) => s.ready += 1,
                (Status::NeedsYou, Some(NeedsReason::Question)) => s.questions += 1,
                (Status::NeedsYou, _) => s.stuck += 1,
                _ => continue,
            }
            news |= new;
        }
        for q in questions {
            s.questions += 1;
            news |= q.ts > from;
        }
        news.then_some(s)
    }

    pub fn needs_you(&self) -> bool {
        self.questions + self.ready + self.tries + self.stuck > 0
    }

    /// "3 done, 1 question, nothing stuck".
    pub fn words(&self) -> String {
        let mut parts = vec![format!("{} done", self.done.len())];
        match self.questions {
            0 => {}
            1 => parts.push("1 question".into()),
            n => parts.push(format!("{n} questions")),
        }
        if self.ready > 0 {
            parts.push(format!("{} ready to accept", self.ready));
        }
        if self.tries > 0 {
            parts.push(format!("{} to try out", self.tries));
        }
        parts.push(if self.stuck > 0 { format!("{} stuck", self.stuck) } else { "nothing stuck".into() });
        parts.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_up_what_happened_while_you_were_gone() {
        let dir = std::env::temp_dir().join(format!("dibs-away-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let store = Store::open(&dir.join("board.db")).unwrap();
        let p = store.add_project(&dir).unwrap().id;
        let card = store.add_card(p, &dibs_core::NewCard::from_thought("Fix it"), "you").unwrap();
        let left = time::now() - 3 * 3600;
        let make = |status, reason, updated| Card { status, reason, updated, ..card.clone() };
        let old = left - 50;
        let cards = [
            make(Status::Done, None, left + 9),
            make(Status::Done, None, old),
            make(Status::NeedsYou, Some(NeedsReason::Review), old),
            make(Status::Todo, None, left + 9),
        ];
        store.set_setting(HERE, &left.to_string()).unwrap();
        let mut a = Away::new(&store);
        a.back(&store, cards.iter(), [].iter()).unwrap();
        let n = a.news.as_ref().unwrap();
        assert_eq!((n.words().as_str(), n.gone.as_str()), ("1 done, 1 ready to accept, nothing stuck", "3h 0m"));

        a.news = None;
        a.back(&store, cards.iter(), [].iter()).unwrap();
        assert!(a.news.is_none(), "you were here all along");
        assert!(Away::new(&store).here.unwrap() > left + 3000, "remembered for next time");
        assert_eq!(Summary::since(left, cards[1..].iter(), [].iter()), None, "nothing new, so nothing to say");
        let try_out = Card { try_out: true, ..make(Status::NeedsYou, None, left + 9) };
        assert_eq!(Summary::since(left, [try_out].iter(), [].iter()).unwrap().words(), "0 done, 1 to try out, nothing stuck");
        let q = Question { id: 1, project_id: p, ts: left + 5, text: "?".into(), choices: vec![] };
        assert_eq!(Summary::since(left, [].iter(), [q].iter()).unwrap().words(), "0 done, 1 question, nothing stuck");
        drop(store);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
