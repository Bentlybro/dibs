//! Where a card goes once its run ends.

use std::path::Path;

use dibs_core::{Card, EventKind, NeedsReason, Phase, Project, Report, Store, git, time::now};

use crate::{accept, prompts};

/// How the process itself ended.
pub struct Ending {
    /// Claude opened the session, so it can be resumed.
    pub started: bool,
    pub stopped_by_you: bool,
    /// What went wrong, or the last thing it said.
    pub text: String,
}

const MAX_NUDGES: i64 = 2;
const MAX_BOUNCES: i64 = 1;
/// Give a network or server hiccup time to pass.
const RETRY_SECS: i64 = 30;

pub fn settle(store: &Store, project: &Project, id: i64, dir: &Path, end: &Ending) -> anyhow::Result<()> {
    // Read again: the agent's tools wrote its report during the run.
    let card = store.card(id)?;
    match (&card.report, card.phase) {
        (Some(Report::Finished(summary)), Phase::Work) => finished(store, project, &card, dir, summary),
        (Some(Report::Question(q)), Phase::Work) => store.to_you(id, NeedsReason::Question, q),
        (Some(Report::Passed(notes)), Phase::Check) => passed(store, project, &card, notes),
        (Some(Report::Failed(notes)), Phase::Check) => failed(store, &card, notes),
        _ if end.stopped_by_you => {
            store.log(id, EventKind::You, "you", "You stopped it", "")?;
            store.to_you(id, NeedsReason::Stopped, "You stopped this one. Send a message to carry on.")
        }
        _ => no_report(store, &card, end),
    }
}

fn finished(store: &Store, project: &Project, card: &Card, dir: &Path, summary: &str) -> anyhow::Result<()> {
    if card.worktree.is_none() {
        return store.to_check(card.id, summary, None, None);
    }
    let dirty = git::dirty_files(dir)?;
    if !dirty.is_empty() {
        return nudge(store, card, &prompts::left_uncommitted(&dirty), "Handed in with uncommitted files", 0);
    }
    let head = git::head(dir)?;
    let base = git::merge_base(dir, &project.base_branch, &head)?;
    store.set_lines(card.id, git::line_counts(dir, &base, &head)?)?;
    if base != head {
        store.log(card.id, EventKind::Board, "board", "Files changed", &git::changed_files(dir, &base, &head)?)?;
    }
    store.to_check(card.id, summary, Some(&base), Some(&head))
}

fn passed(store: &Store, project: &Project, card: &Card, notes: &str) -> anyhow::Result<()> {
    store.set_check_notes(card.id, notes)?;
    store.to_you(card.id, NeedsReason::Review, "")?;
    if project.auto_accept {
        accept::accept(store, card.id, "board")?;
    }
    Ok(())
}

fn failed(store: &Store, card: &Card, notes: &str) -> anyhow::Result<()> {
    store.set_check_notes(card.id, notes)?;
    if card.in_place {
        // Your own session did this one, so there is no worker to send it to.
        return store.to_you(card.id, NeedsReason::Stuck, &format!("The checker turned it down:\n{notes}"));
    }
    if card.bounces >= MAX_BOUNCES {
        return store.to_you(card.id, NeedsReason::Stuck, &format!("The checker turned it down twice. The latest reason:\n{notes}"));
    }
    store.count_bounce(card.id)?;
    store.to_worker(card.id, &prompts::failed_check(notes))
}

/// It ended without saying how it went.
fn no_report(store: &Store, card: &Card, end: &Ending) -> anyhow::Result<()> {
    if store.usage().over(100, now()).is_some() {
        // Out of Claude usage. The card waits in Doing until the limit resets.
        return store.log(card.id, EventKind::Board, "board", "Paused: Claude limit reached", &end.text);
    }
    if card.phase == Phase::Check {
        if card.nudges >= MAX_NUDGES {
            store.set_check_notes(card.id, "The checker never gave a verdict, so this has not been checked.")?;
            return store.to_you(card.id, NeedsReason::Review, "");
        }
        store.log(card.id, EventKind::Error, "board", "The checker ended without a verdict", &end.text)?;
        return store.count_nudge(card.id, RETRY_SECS);
    }
    if !end.started {
        // The session may be gone; the next try starts a new one, which can
        // read the card's story.
        store.forget_session(card.id)?;
    }
    let message = match (&card.next_prompt, end.started) {
        // It never saw this message, so keep it.
        (Some(p), false) => p.clone(),
        _ => prompts::NOT_HANDED_IN.to_string(),
    };
    let wait = if end.started { 0 } else { RETRY_SECS };
    nudge(store, card, &message, "Ended without handing in", wait)
}

fn nudge(store: &Store, card: &Card, message: &str, why: &str, wait: i64) -> anyhow::Result<()> {
    store.log(card.id, EventKind::Board, "board", why, "")?;
    if card.nudges >= MAX_NUDGES {
        return store.to_you(card.id, NeedsReason::Stuck, &format!("{why}, {} times in a row. Its log has the details.", card.nudges + 1));
    }
    store.count_nudge(card.id, wait)?;
    store.to_worker(card.id, message)
}
