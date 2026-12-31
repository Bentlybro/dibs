//! The folder a card is worked on in.

use std::path::{Path, PathBuf};

use dibs_core::{Card, EventKind, Mode, Project, Store, git};

/// Find or make the card's folder. A card that already has a worktree keeps
/// it, even if the project's setting changed since.
pub fn prepare(store: &Store, project: &Project, card: &Card) -> anyhow::Result<PathBuf> {
    if card.in_place || (project.mode == Mode::Shared && card.worktree.is_none()) {
        return Ok(PathBuf::from(&project.path));
    }
    let w = git::create(Path::new(&project.path), &project.base_branch, card.id)?;
    if card.worktree.is_none() {
        store.set_worktree(card.id, &w)?;
        let place = w.path.display().to_string();
        store.log(card.id, EventKind::Board, "board", &format!("Made branch {}", w.branch), &place)?;
    }
    Ok(w.path)
}

/// Tidy up after a merge. Anything git won't remove stays, and the card says so.
pub fn clean_up(store: &Store, project: &Project, card: &Card) -> anyhow::Result<()> {
    let root = Path::new(&project.path);
    if let Some(path) = &card.worktree {
        if let Err(e) = git::remove(root, Path::new(path)) {
            return store.log(card.id, EventKind::Error, "board", "Left the working copy in place", &format!("{path}\n{e}"));
        }
        store.clear_worktree(card.id)?;
    }
    if let Some(branch) = &card.branch
        && let Err(e) = git::delete_branch(root, branch)
    {
        store.log(card.id, EventKind::Error, "board", "Left the branch in place", &e.to_string())?;
    }
    Ok(())
}
