//! Earlier chats the planner of a project could learn from.

use std::path::Path;

use dibs_core::{
    Project,
    chats::{self, Chat},
};

pub fn all(p: &Project) -> (Vec<Chat>, Option<String>) {
    let game = Path::new(&p.game).file_name().unwrap_or_default().to_string_lossy();
    let docs = Some(Path::new(&p.docs)).filter(|d| !d.as_os_str().is_empty());
    chats::older(Path::new(&p.path), &game, docs)
}

pub fn picked(p: &Project, ids: &[String]) -> Vec<Chat> {
    all(p).0.into_iter().filter(|c| ids.contains(&c.id)).collect()
}
