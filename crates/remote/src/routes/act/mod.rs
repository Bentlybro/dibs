//! Everything the phone can do to the board.

mod project;
mod settings;

use std::sync::Arc;

use anyhow::{Context, ensure};
use axum::{Json, extract::State as At};
use dibs_core::{NewCard, Status, Store, images};
use serde::Deserialize;
use serde_json::{Value, json};

use super::{App, Problem, picture};
use crate::state::State;

#[derive(Deserialize)]
pub struct Request {
    /// Made up by the phone, so sending something twice does it once.
    key: String,
    #[serde(flatten)]
    act: Act,
}

#[derive(Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
enum Act {
    /// Straight to Ideas.
    Idea { project: i64, text: String, #[serde(default)] pictures: Vec<String> },
    /// To the planner, who turns it into cards.
    Tell { project: i64, text: String, #[serde(default)] pictures: Vec<String> },
    /// Your answer to the planner's question.
    Answer { question: i64, text: String },
    Skip { question: i64, project: i64 },
    Reply { card: i64, text: String, #[serde(default)] pictures: Vec<String> },
    Accept { card: i64 },
    Stop { card: i64 },
    /// Hand a card your own session took back to the workers.
    GiveBack { card: i64 },
    /// Have the planner turn a rough idea into a proper card.
    WriteUp { card: i64 },
    Move { card: i64, to: String },
    MoveTogether { cards: Vec<i64>, to: String },
    Archive { card: i64 },
    Running { project: i64, on: bool },
    StopPlanner { project: i64 },
    NewChat { project: i64 },
    /// Carry on with this Claude session in the chat, as a copy.
    ContinueSession { project: i64, session: String },
    /// Let the planner read these earlier chats.
    GiveChats { project: i64, chats: Vec<String> },
    Settings(settings::Change),
    AddProject { path: String },
    RemoveProject { project: i64 },
    StartDreamport(project::Dreamport),
}

pub async fn act(At(state): App, Json(request): Json<Request>) -> Result<Json<Value>, Problem> {
    let store = state.store();
    if !store.request_is_done(&request.key)? {
        run(&store, &state, request.act)?;
        store.request_done(&request.key)?;
        state.boards.changed();
        state.runner.wake();
    }
    Ok(Json(json!({ "ok": true })))
}

fn run(store: &Store, state: &Arc<State>, act: Act) -> anyhow::Result<()> {
    let runner = &state.runner;
    match act {
        Act::Idea { project, text, pictures } => {
            let words = if text.trim().is_empty() { "Picture" } else { &text };
            let card = NewCard { images: picture::find(&pictures)?, ..NewCard::from_thought(words) };
            store.add_card(store.project(project)?.id, &card, "you")?;
        }
        Act::Tell { project, text, pictures } => {
            let pictures = picture::find(&pictures)?;
            ensure!(!text.trim().is_empty() || !pictures.is_empty(), "Write something first.");
            store.tell_planner(store.project(project)?.id, &text, &pictures)?;
        }
        Act::Answer { question, text } => store.answer(question, &text)?,
        Act::Skip { question, project } => store.close_question(question, project)?,
        Act::Reply { card, text, pictures } => store.reply(card, &images::mention(&text, &picture::find(&pictures)?))?,
        Act::Accept { card } => {
            ensure!(store.card(card)?.can_accept(), "Card {card} isn't ready to accept any more.");
            runner.accept(card);
        }
        Act::Stop { card } => runner.stop_card(card),
        Act::GiveBack { card } => store.give_back(card)?,
        Act::WriteUp { card } => store.ask_write_up(card)?,
        Act::Move { card, to } => store.move_unstarted(card, column(&to)?, "you")?,
        Act::MoveTogether { cards, to } => store.move_together(&cards, column(&to)?)?,
        Act::Archive { card } => store.archive_done(card)?,
        Act::Running { project, on } => store.set_running(project, on)?,
        Act::StopPlanner { project } => runner.stop_planner(project),
        Act::NewChat { project } => {
            project::planner_is_free(state, project)?;
            store.restart_chat(project, None)?;
        }
        Act::ContinueSession { project, session } => {
            project::planner_is_free(state, project)?;
            project::has_session(&store.project(project)?.path, &session)?;
            store.continue_session(project, &session)?;
        }
        Act::GiveChats { project, chats } => project::give_chats(state, &store.project(project)?, chats)?,
        Act::Settings(change) => settings::save(store, change)?,
        Act::AddProject { path } => drop(store.add_project(path.as_ref())?),
        Act::RemoveProject { project } => project::remove(store, state, project)?,
        Act::StartDreamport(d) => project::start_dreamport(store, state, d)?,
    }
    Ok(())
}

fn column(name: &str) -> anyhow::Result<Status> {
    Status::parse(name).with_context(|| format!("There is no column {name}."))
}
