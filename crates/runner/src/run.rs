//! One run of one agent on one card, from start to finish, on its own thread.

use std::{path::Path, sync::atomic::Ordering};

use dibs_core::{Card, EventKind, NeedsReason, Phase, Project, Status, Store, steps};

use crate::{
    command::{self, Session},
    leash::Leash,
    outcome::{self, Ending},
    pipe, prompts,
    stream::Item,
    workspace,
};

const NO_AUTO: &str = "Claude Code didn't start in auto mode, which workers need to get anything done by themselves. \
If your work manages your Claude account, an admin may have switched it off. Otherwise, pick a newer model in Settings.";

pub fn run(store: &Store, id: i64, leash: &Leash) -> anyhow::Result<()> {
    if store.card(id)?.status == Status::Todo && !store.claim(id)? {
        return Ok(());
    }
    let card = store.card(id)?;
    if card.status != Status::Doing {
        return Ok(());
    }
    let project = store.project(card.project_id)?;
    if let Err(e) = work(store, &project, &card, leash) {
        store.log(id, EventKind::Error, "board", "Could not run this card", &format!("{e:#}"))?;
        store.to_you(id, NeedsReason::Stuck, &format!("Could not run this card: {e:#}"))?;
    }
    Ok(())
}

fn work(store: &Store, project: &Project, card: &Card, leash: &Leash) -> anyhow::Result<()> {
    let dir = workspace::prepare(store, project, card)?;
    // The worktree step may have changed the card.
    let card = &store.card(card.id)?;
    let (session, prompt) = opening(card);
    store.begin_run(card.id)?;
    let title = match (card.phase, &session) {
        (Phase::Check, _) => "Checker started",
        (Phase::Work, Session::New(_)) => "Worker started",
        (Phase::Work, _) => "Worker resumed",
    };
    store.log(card.id, EventKind::Board, "board", title, "")?;
    let end = drive(store, project, card, &dir, &session, prompt, leash)?;
    if leash.closing.load(Ordering::SeqCst) {
        return Ok(());
    }
    outcome::settle(store, project, card.id, &dir, &end)
}

/// Which session to use, and what to say first.
fn opening(card: &Card) -> (Session, String) {
    let fresh = || Session::New(uuid::Uuid::new_v4().to_string());
    match (card.phase, &card.session_id) {
        // A checker always starts clean, so it can't be swayed by the builder.
        (Phase::Check, _) => (fresh(), prompts::check(card)),
        (Phase::Work, None) => (fresh(), prompts::card(card)),
        (Phase::Work, Some(s)) => {
            let say = card.next_prompt.clone().unwrap_or_else(|| prompts::CARRY_ON.into());
            (Session::Resume(s.clone()), say)
        }
    }
}

fn drive(
    store: &Store,
    project: &Project,
    card: &Card,
    dir: &Path,
    session: &Session,
    prompt: String,
    leash: &Leash,
) -> anyhow::Result<Ending> {
    let mut end = Ending { started: false, stopped_by_you: false, text: String::new() };
    let cmd = command::worker(project, card, dir, session);
    let exit = pipe::follow(cmd, prompt, leash, |item| record(store, card, item, &mut end))?;
    end.stopped_by_you = leash.stopped.load(Ordering::SeqCst);
    if !leash.cut() && !exit.ok && !exit.errors.is_empty() {
        store.log(card.id, EventKind::Error, "board", "Claude reported an error", &exit.errors)?;
        end.text = exit.errors;
    }
    Ok(end)
}

/// Copy one thing the agent did onto the card.
fn record(store: &Store, card: &Card, item: Item, end: &mut Ending) -> anyhow::Result<()> {
    let who = if card.phase == Phase::Check { "checker" } else { "worker" };
    match item {
        Item::Started { session, mode } => {
            // It would be refused every command, and look broken instead.
            anyhow::ensure!(mode.is_empty() || mode == "auto", NO_AUTO);
            end.started = true;
            if card.phase == Phase::Work {
                store.session_started(card.id, &session)?;
            }
        }
        Item::Say(text) => {
            store.log(card.id, EventKind::Say, who, "", &text)?;
            end.text = text;
        }
        Item::Tool { title, detail } => store.log(card.id, EventKind::Tool, who, &title, &detail)?,
        Item::Output { of, text, failed } => {
            let (kind, mark) = if failed { (EventKind::Error, steps::FAILED) } else { (EventKind::Tool, steps::RESULT) };
            let title = if of.is_empty() { mark.to_string() } else { format!("{mark}: {of}") };
            store.log(card.id, kind, who, &title, &text)?;
        }
        Item::Drafting(_) => {}
        Item::Limits(windows) => store.record_usage(windows)?,
        Item::Ended { failed, text } => {
            if failed {
                store.log(card.id, EventKind::Error, who, "The run failed", &text)?;
            }
            if !text.is_empty() {
                end.text = text;
            }
        }
    }
    Ok(())
}
