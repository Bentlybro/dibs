//! What happens when a card is accepted.

use std::path::Path;

use anyhow::ensure;
use dibs_core::{Card, EventKind, Store, git};

use crate::{prompts, workspace};

/// Merge the exact commit that was checked, then file the card under Done.
/// A clash sends the card back to its worker instead. If something else is in
/// the way, the card stays in Needs you and says what.
pub fn accept(store: &Store, id: i64, who: &str) -> anyhow::Result<()> {
    store.set_merge_problem(id, "")?;
    if let Err(e) = attempt(store, id, who) {
        let why = format!("{e:#}");
        store.set_merge_problem(id, &why)?;
        store.log(id, EventKind::Error, "board", "Could not merge it", &why)?;
    }
    Ok(())
}

fn attempt(store: &Store, id: i64, who: &str) -> anyhow::Result<()> {
    let card = store.card(id)?;
    ensure!(card.can_accept(), "Card {id} isn't ready to accept.");
    let project = store.project(card.project_id)?;
    store.log(id, if who == "you" { EventKind::You } else { EventKind::Board }, who, if card.try_out { "You tried it and it works" } else { "Accepted" }, "")?;

    if let Some(commit) = to_merge(&card) {
        let base = &project.base_branch;
        let message = format!("Merge card #{id}: {}", card.title);
        match git::merge(Path::new(&project.path), base, commit, &message)? {
            git::MergeResult::Merged(m) => {
                store.log(id, EventKind::Board, "board", &format!("Merged into {base}"), &m)?;
            }
            git::MergeResult::Conflict(files) => {
                store.log(id, EventKind::Board, "board", &format!("Clashes with {base}, so back to the worker"), &files)?;
                return store.to_worker(id, &prompts::conflict(base, &files));
            }
        }
    }
    store.finish(id)?;
    store.log(id, EventKind::Board, "board", "Done", "")?;
    workspace::clean_up(store, &project, &card)
}

fn to_merge(card: &Card) -> Option<&str> {
    let head = card.head_commit.as_deref()?;
    (card.base_commit.as_deref() != Some(head)).then_some(head)
}
