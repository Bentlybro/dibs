use std::collections::HashMap;

use dibs_core::{Card, Phase, Project, Status, waits_for};
use serde::Serialize;

#[derive(Serialize)]
pub struct CardLook {
    id: i64,
    title: String,
    status: &'static str,
    state: &'static str,
    note: String,
    live: bool,
    /// Unfinished cards it comes right after.
    after: Vec<i64>,
    /// One of those is still an idea, which workers never take.
    stuck: bool,
    first: bool,
    updated: i64,
    added: i64,
    removed: i64,
}

pub fn look(c: &Card, all: &[Card], p: &Project, live: bool, notes: &HashMap<i64, String>) -> CardLook {
    let after = waits_for(c, all);
    CardLook {
        id: c.id,
        title: c.title.clone(),
        status: c.status.key(),
        state: state_of(c, p, live),
        note: notes.get(&c.id).cloned().unwrap_or_default(),
        live,
        stuck: all.iter().any(|x| x.status == Status::Idea && after.contains(&x.id)),
        after,
        first: c.priority == 1,
        updated: c.updated,
        added: c.lines_added,
        removed: c.lines_removed,
    }
}

/// What a card is up to, in a word or two. The same words as in the window.
pub fn state_of(c: &Card, p: &Project, live: bool) -> &'static str {
    match c.status {
        Status::NeedsYou if !c.merge_problem.is_empty() => "Can't merge",
        Status::NeedsYou => c.call(),
        Status::Doing if c.held => "In your session",
        Status::Doing if live && !p.running => "Finishing",
        Status::Doing if live && c.phase == Phase::Check => "Checking",
        Status::Doing if live => "Working",
        Status::Doing if !p.running => "Paused",
        Status::Doing => "Next in line",
        _ => "",
    }
}
