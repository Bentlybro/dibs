//! What the phone is told. Long texts stay out; it asks for those when you
//! open something.

use std::collections::HashSet;

use dibs_core::Store;
use serde::Serialize;

use super::{
    limits::{self, Limit},
    project::{self, ProjectLook},
};

/// Goes up when the phone can ask for something new, so a newer app knows what
/// an older PC can't do yet.
const CAN: u32 = 2;

#[derive(Serialize)]
pub struct Board {
    can: u32,
    pc: String,
    addresses: Vec<String>,
    limits: Vec<Limit>,
    pause_at: i64,
    /// Why no new cards are started, if a limit is nearly used up.
    holding: Option<String>,
    /// The newest version of the phone app that this PC can give.
    app: Option<u32>,
    projects: Vec<ProjectLook>,
}

pub fn board(store: &Store, live: &HashSet<i64>, planning: &[i64], addresses: Vec<String>, app: Option<u32>) -> anyhow::Result<Board> {
    let (usage, pause_at) = (store.usage(), store.pause_at());
    Ok(Board {
        can: CAN,
        pc: dibs_core::host::name(),
        addresses,
        limits: limits::all(&usage),
        holding: limits::holding(&usage, pause_at),
        pause_at,
        app,
        projects: store.projects()?.iter().map(|p| project::look(store, p, live, planning.contains(&p.id))).collect::<Result<_, _>>()?,
    })
}
