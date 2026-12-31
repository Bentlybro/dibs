//! Everything a window needs to draw the board, in one piece. The window reads
//! it from its own store, or gets it from dibs on another PC.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{Card, ChatLine, Event, Project, Question, Store, usage::Usage};

/// What the window has open. The long parts come only for that.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Open {
    pub project: Option<i64>,
    pub card: Option<i64>,
    /// The last of that card's events the window already has.
    #[serde(default)]
    pub after: i64,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Snapshot {
    pub projects: Vec<Project>,
    /// Cards of every project.
    pub cards: Vec<Card>,
    pub questions: Vec<Question>,
    /// What each working card last said it was doing.
    pub notes: BTreeMap<i64, String>,
    /// What the agent on each of those is doing this moment.
    pub steps: BTreeMap<i64, String>,
    /// Of the open project.
    pub chat: Vec<ChatLine>,
    /// New ones of the open card.
    pub events: Vec<Event>,
    pub usage: Usage,
    pub pause_at: i64,
}

impl Snapshot {
    pub fn read(store: &Store, open: Open) -> anyhow::Result<Self> {
        let mut s = Self { projects: store.projects()?, usage: store.usage(), pause_at: store.pause_at(), ..Default::default() };
        for p in &s.projects {
            s.cards.extend(store.cards(p.id)?);
            s.questions.extend(store.questions(p.id)?);
            s.notes.extend(store.latest_notes(p.id)?);
            s.steps.extend(store.latest_steps(p.id)?);
        }
        if let Some(p) = open.project.filter(|id| s.projects.iter().any(|p| p.id == *id)) {
            s.chat = store.chat(p)?;
        }
        if let Some(card) = open.card {
            s.events = store.events(card, open.after)?;
        }
        Ok(s)
    }
}

/// What a busy planner is doing, and since when.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Planning {
    pub doing: String,
    pub since: i64,
}

/// A snapshot as another PC sends it, with who is at work there.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Mirror {
    /// Changes whenever anything in it does.
    #[serde(default)]
    pub rev: String,
    pub pc: String,
    /// Where that PC can be found, for next time.
    pub addresses: Vec<String>,
    pub board: Snapshot,
    /// Cards an agent is on.
    pub live: Vec<i64>,
    pub planners: BTreeMap<i64, Planning>,
}
