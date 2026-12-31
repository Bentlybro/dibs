//! Bigger things that happen to a whole project.

use std::{path::Path, sync::Arc, thread};

use anyhow::ensure;
use dibs_core::{Project, Store, chats, dreamport::Start, sessions};
use serde::Deserialize;

use crate::{earlier, state::State};

pub fn planner_is_free(state: &State, project: i64) -> anyhow::Result<()> {
    ensure!(state.runner.planner(project).is_none(), "The planner is still answering. Stop it first.");
    Ok(())
}

pub fn has_session(folder: &str, session: &str) -> anyhow::Result<()> {
    ensure!(sessions::saved(Path::new(folder)).iter().any(|s| s.id == session), "That Claude session isn't there any more.");
    Ok(())
}

pub fn remove(store: &Store, state: &State, project: i64) -> anyhow::Result<()> {
    let live = state.runner.live();
    let busy = store.cards(project)?.iter().any(|c| live.contains(&c.id));
    ensure!(!busy && state.runner.planner(project).is_none(), "Someone is still working on this project. Stop them first.");
    store.hide_project(project)
}

/// Reading a long chat takes a while, so this answers at once and the planner
/// gets them when they are ready. If that fails, the chat says so.
pub fn give_chats(state: &Arc<State>, p: &Project, ids: Vec<String>) -> anyhow::Result<()> {
    ensure!(!ids.is_empty(), "Tick a chat first.");
    let (state, p) = (state.clone(), p.clone());
    thread::spawn(move || {
        let words = chats::read(&earlier::picked(&p, &ids));
        let store = state.store();
        let _ = match words {
            Ok(words) => store.give_chats(p.id, &words),
            Err(why) => store.planner_problem(p.id, &why),
        };
        state.boards.changed();
        state.runner.wake();
    });
    Ok(())
}

#[derive(Deserialize)]
pub struct Dreamport {
    name: String,
    game: String,
    folder: String,
    /// Empty when you have none.
    #[serde(default)]
    docs: String,
    #[serde(default)]
    extra: String,
    session: Option<String>,
}

pub fn start_dreamport(store: &Store, state: &State, d: Dreamport) -> anyhow::Result<()> {
    ensure!(!d.name.trim().is_empty(), "Give it a name first.");
    if let Some(session) = &d.session {
        if let Some(p) = store.project_at(Path::new(&d.folder))? {
            planner_is_free(state, p.id)?;
        }
        has_session(&d.folder, session)?;
    }
    store.start_dreamport(&Start {
        name: d.name.trim().into(),
        game: d.game.into(),
        folder: d.folder.into(),
        docs: Some(d.docs).filter(|d| !d.is_empty()).map(Into::into),
        extra: d.extra,
        session: d.session,
    })?;
    Ok(())
}
