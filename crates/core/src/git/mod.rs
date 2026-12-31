//! Git through the normal `git` program, so your config and hooks apply.

mod diff;
mod merge;
mod run;
mod worktree;

pub use diff::{changed_files, diff_text, line_counts, merge_base};
pub use merge::{MergeResult, merge};
pub use worktree::{Worktree, create, delete_branch, remove};

use std::path::Path;

use run::git;

pub fn is_repo(dir: &Path) -> bool {
    git(dir, &["rev-parse", "--is-inside-work-tree"]).is_ok_and(|s| s == "true")
}

/// True when `dir` is the top of its repo and there is a commit to branch from.
pub fn can_use_worktrees(dir: &Path) -> bool {
    git(dir, &["rev-parse", "--show-prefix"]).is_ok_and(|s| s.is_empty()) && head(dir).is_ok()
}

pub fn head(dir: &Path) -> anyhow::Result<String> {
    git(dir, &["rev-parse", "--verify", "HEAD"])
}

pub fn current_branch(dir: &Path) -> Option<String> {
    git(dir, &["symbolic-ref", "--short", "HEAD"]).ok()
}

/// Uncommitted or untracked files, one per line.
pub fn dirty_files(dir: &Path) -> anyhow::Result<String> {
    git(dir, &["status", "--porcelain"])
}
