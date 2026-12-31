use std::path::Path;

use anyhow::bail;

use super::{current_branch, run::git};

pub enum MergeResult {
    Merged(String),
    /// The merge was undone; the text lists the files that clash.
    Conflict(String),
}

/// Merge exactly `commit` into `base`, which must be checked out in `project`.
pub fn merge(project: &Path, base: &str, commit: &str, message: &str) -> anyhow::Result<MergeResult> {
    let on = current_branch(project).unwrap_or_else(|| "no branch".into());
    if on != base {
        bail!("The project folder is on {on}, but cards merge into {base}. Switch to {base} and accept again.");
    }
    if in_progress(project) {
        bail!("There is an unfinished merge in the project folder. Finish or abort it, then accept again.");
    }
    if let Err(e) = git(project, &["merge", "--no-ff", "-m", message, commit]) {
        // Without a merge in progress git changed nothing, for example because
        // your own uncommitted edits are in the way.
        if !in_progress(project) {
            let yours = in_the_way(project, commit).unwrap_or_default();
            if yours.is_empty() {
                return Err(e);
            }
            bail!("You have changes of your own that aren't committed yet, in {}. Commit or undo them, then accept again.", yours.join(", "));
        }
        let files = git(project, &["diff", "--name-only", "--diff-filter=U"]).unwrap_or_default();
        git(project, &["merge", "--abort"])?;
        if files.is_empty() {
            return Err(e);
        }
        return Ok(MergeResult::Conflict(files));
    }
    Ok(MergeResult::Merged(super::head(project)?))
}

fn in_progress(project: &Path) -> bool {
    git(project, &["rev-parse", "--verify", "--quiet", "MERGE_HEAD"]).is_ok()
}

/// Your uncommitted files that the merge would have to change.
fn in_the_way(project: &Path, commit: &str) -> anyhow::Result<Vec<String>> {
    let list = |args: &[&str]| -> anyhow::Result<Vec<String>> {
        Ok(git(project, args)?.split('\0').filter(|f| !f.is_empty()).map(str::to_string).collect())
    };
    let mut yours = list(&["diff", "--name-only", "-z", "HEAD"])?;
    yours.extend(list(&["ls-files", "--others", "--exclude-standard", "-z"])?);
    let theirs = list(&["diff", "--name-only", "-z", &format!("HEAD...{commit}")])?;
    yours.retain(|f| theirs.contains(f));
    Ok(yours)
}
