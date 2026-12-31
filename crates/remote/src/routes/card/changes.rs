//! The card's diff.

use std::path::PathBuf;

use axum::{
    Json,
    extract::{Path, State as At},
};
use dibs_core::git;
use serde::Serialize;

use crate::routes::{App, Problem, slow::slowly};

/// Nobody reads more than this on a phone, and it has to stay quick.
const MOST_LINES: usize = 6000;
const LONGEST_LINE: usize = 400;

#[derive(Serialize)]
pub struct Changes {
    lines: Vec<String>,
    /// How many lines were left out.
    cut: usize,
}

pub async fn look(At(state): App, Path(id): Path<i64>) -> Result<Json<Changes>, Problem> {
    let (dir, commits) = {
        let store = state.store();
        let c = store.card(id)?;
        (PathBuf::from(store.project(c.project_id)?.path), c.base_commit.zip(c.head_commit))
    };
    slowly(move || {
        let text = commits.map(|(from, to)| git::diff_text(&dir, &from, &to)).transpose()?.unwrap_or_default();
        Ok(cut(&text))
    })
    .await
}

fn cut(text: &str) -> Changes {
    let lines = text.lines().take(MOST_LINES).map(|l| l.replace('\t', "    ").chars().take(LONGEST_LINE).collect()).collect();
    Changes { lines, cut: text.lines().count().saturating_sub(MOST_LINES) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_huge_diff_is_cut_and_says_so() {
        let c = cut(&format!("+\tone\n{}\n{}", "é".repeat(1000), "x\n".repeat(MOST_LINES)));
        assert_eq!((c.lines.len(), c.cut), (MOST_LINES, 2));
        assert_eq!((c.lines[0].as_str(), c.lines[1].chars().count()), ("+    one", LONGEST_LINE));
    }
}
