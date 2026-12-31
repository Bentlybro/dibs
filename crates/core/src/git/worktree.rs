use std::path::{Path, PathBuf};

use super::run::git;

pub struct Worktree {
    pub path: PathBuf,
    pub branch: String,
    pub base_commit: String,
}

/// Make (or find again) the worktree and branch for one card.
pub fn create(project: &Path, base_branch: &str, card: i64) -> anyhow::Result<Worktree> {
    let path = crate::paths::worktree(project, card);
    let branch = format!("dibs/card-{card}");
    let p = path.to_string_lossy().to_string();
    let branch_exists = git(project, &["rev-parse", "--verify", "--quiet", &format!("refs/heads/{branch}")]).is_ok();
    if !path.join(".git").exists() {
        // Forget worktrees whose folders are gone, so git lets us add it again.
        git(project, &["worktree", "prune"])?;
        if branch_exists {
            git(project, &["worktree", "add", &p, &branch])?;
        } else {
            git(project, &["worktree", "add", "-b", &branch, &p, base_branch])?;
        }
    }
    let base_commit = super::merge_base(project, base_branch, &branch)?;
    Ok(Worktree { path, branch, base_commit })
}

/// Remove a worktree. Git refuses if it holds uncommitted work, and we let it.
pub fn remove(project: &Path, path: &Path) -> anyhow::Result<()> {
    git(project, &["worktree", "remove", &path.to_string_lossy()])?;
    if let Some(parent) = path.parent() {
        // Only succeeds when no other card is using it.
        let _ = std::fs::remove_dir(parent);
    }
    Ok(())
}

/// Delete a branch that is already merged; git refuses otherwise.
pub fn delete_branch(project: &Path, branch: &str) -> anyhow::Result<()> {
    git(project, &["branch", "-d", branch]).map(|_| ())
}
