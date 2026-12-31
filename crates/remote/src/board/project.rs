use std::collections::HashSet;

use dibs_core::{Card, Project, Question, Status, Store};
use serde::Serialize;

use super::{
    card::{self, CardLook},
    chat::{self, LineLook},
};

const DONE_SHOWN: usize = 100;
/// The phone asks for the rest of the chat when you scroll back.
const CHAT_SHOWN: usize = 40;

#[derive(Serialize)]
pub struct ProjectLook {
    id: i64,
    name: String,
    path: String,
    running: bool,
    /// Set while the planner is busy. What it is doing is in `now`.
    planner: Option<&'static str>,
    questions: Vec<QuestionLook>,
    /// How many are finished, also those too old to be in `cards`.
    done: usize,
    cards: Vec<CardLook>,
    chat: Vec<LineLook>,
    /// There is more chat than this.
    more_chat: bool,
}

#[derive(Serialize)]
struct QuestionLook {
    id: i64,
    ts: i64,
    text: String,
    choices: Vec<String>,
}

pub fn look(store: &Store, p: &Project, live: &HashSet<i64>, planning: bool) -> anyhow::Result<ProjectLook> {
    let notes = store.latest_notes(p.id)?;
    let all = store.cards(p.id)?;
    let (mut done, mut cards): (Vec<&Card>, Vec<&Card>) = all.iter().partition(|c| c.status == Status::Done);
    done.sort_by_key(|c| std::cmp::Reverse(c.updated));
    cards.extend(done.iter().take(DONE_SHOWN));
    let chat = store.chat(p.id)?;
    let skip = chat.len().saturating_sub(CHAT_SHOWN);
    Ok(ProjectLook {
        id: p.id,
        name: p.name.clone(),
        path: p.path.clone(),
        running: p.running,
        planner: planning.then_some("Thinking"),
        questions: store.questions(p.id)?.into_iter().map(question).collect(),
        done: done.len(),
        cards: cards.into_iter().map(|c| card::look(c, &all, p, live.contains(&c.id), &notes)).collect(),
        chat: chat.into_iter().skip(skip).map(chat::line).collect(),
        more_chat: skip > 0,
    })
}

fn question(q: Question) -> QuestionLook {
    QuestionLook { id: q.id, ts: q.ts, text: q.text, choices: q.choices }
}
