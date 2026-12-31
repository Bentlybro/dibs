use std::path::Path;

use super::run::git;

pub fn merge_base(dir: &Path, a: &str, b: &str) -> anyhow::Result<String> {
    git(dir, &["merge-base", a, b])
}

/// Each changed file with its line counts, between two commits.
pub fn changed_files(dir: &Path, from: &str, to: &str) -> anyhow::Result<String> {
    git(dir, &["diff", "--stat=100", from, to])
}

/// Lines added and removed. Binary files count as none.
pub fn line_counts(dir: &Path, from: &str, to: &str) -> anyhow::Result<(i64, i64)> {
    let out = git(dir, &["diff", "--numstat", from, to])?;
    Ok(out.lines().fold((0, 0), |(a, r), line| {
        let mut n = line.split('\t').map(|x| x.parse::<i64>().unwrap_or(0));
        (a + n.next().unwrap_or(0), r + n.next().unwrap_or(0))
    }))
}

pub fn diff_text(dir: &Path, from: &str, to: &str) -> anyhow::Result<String> {
    git(dir, &["diff", "--no-color", from, to])
}
