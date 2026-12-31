//! The words agents get. The long texts are Markdown files next to this one.

mod docs;

use dibs_core::{Card, Mode, Phase, Project, images};

pub const CARRY_ON: &str = "You were interrupted. Look at what is already done, then carry on with the card.";
pub const NOT_HANDED_IN: &str = "You stopped without handing the card in. If the work is complete and tested, call finish. If you need the person, call ask. Otherwise keep going.";

/// Standing rules for a worker or checker.
pub fn rules(project: &Project, card: &Card) -> String {
    let mode = if card.in_place { Mode::Shared } else { project.mode };
    let mut out = match card.phase {
        Phase::Work => include_str!("worker.md").to_string(),
        Phase::Check => include_str!("checker.md").to_string(),
    };
    out += &match (card.phase, mode) {
        (Phase::Work, Mode::Worktree) => include_str!("worker_worktree.md").replace("{base}", &project.base_branch),
        (Phase::Work, Mode::Shared) => include_str!("worker_shared.md").to_string(),
        (Phase::Check, _) => String::new(),
    };
    out + &about(project)
}

/// What you told dibs about this project: your rules and your docs.
fn about(project: &Project) -> String {
    let rules = match project.notes.trim() {
        "" => String::new(),
        notes => format!("\n## Rules for this project\n{notes}\n"),
    };
    let dreamport = match project.game.as_str() {
        "" => String::new(),
        game => include_str!("dreamport.md").replace("{game}", game),
    };
    // Your own rules come last, so they win.
    dreamport + &rules + &docs::docs(project)
}

fn background(card: &Card) -> String {
    if card.background.is_empty() {
        return String::new();
    }
    format!("\nBackground, to know and not to do:\n{}\n", card.background)
}

/// Your own words, for whoever builds or checks the card.
fn own_words(card: &Card) -> String {
    let Some(said) = card.own_words() else { return String::new() };
    format!("\nThe person's own words, which the card was written from. They may also mention things that have their own cards:\n<<<\n{said}\n>>>\n")
}

fn guides(card: &Card) -> String {
    if card.guides.is_empty() {
        return String::new();
    }
    format!("\nRead these docs before you start:\n- {}\n", card.guides.join("\n- "))
}

pub fn planner(project: &Project) -> String {
    include_str!("planner.md").replace("{project}", &project.name) + &about(project) + dreamport_plan(project)
}

fn dreamport_plan(project: &Project) -> &'static str {
    if project.game.is_empty() { "" } else { include_str!("dreamport_planner.md") }
}

/// For one of your own sessions that gets the board added.
pub fn session(project: &Project) -> String {
    include_str!("session.md").replace("{project}", &project.name) + &about(project)
}

/// The first message a worker gets.
pub fn card(card: &Card) -> String {
    let mut out = format!("Your card is #{}: {}\n\n{}\n", card.id, card.title, card.body);
    out += &background(card);
    out += &guides(card);
    if !card.done_when.is_empty() {
        out += &format!("\nDone when:\n{}\n", card.done_when);
    }
    out += &own_words(card);
    if !card.depends_on.is_empty() {
        let ids: Vec<_> = card.depends_on.iter().map(|d| format!("#{d}")).collect();
        out += &format!("\nIt builds on {}, already done. read_card shows what they did.\n", ids.join(", "));
    }
    if let Some(p) = &card.next_prompt {
        out += &format!("\nThis card was worked on before; read_card shows its story. The latest message for you:\n{p}\n");
    }
    images::mention(&out, &card.images)
}

/// The message a checker gets.
pub fn check(card: &Card) -> String {
    let mut out = format!(
        "Check card #{}: {}\n\nWhat was asked:\n{}\n\nDone when:\n{}\n\nThe builder says:\n{}\n",
        card.id,
        card.title,
        card.body,
        if card.done_when.is_empty() { "(nothing written; judge by what was asked)" } else { &card.done_when },
        card.summary
    );
    out += &background(card);
    out += &own_words(card);
    out += &guides(card);
    match (&card.base_commit, &card.head_commit) {
        (Some(b), Some(h)) if b != h => out += &format!("\nThe change is `git diff {b} {h}`.\n"),
        (Some(_), Some(_)) => out += "\nThe builder committed no changes.\n",
        _ => out += "\nThe work was done straight in this folder, so there may be no commit to look at.\n",
    }
    images::mention(&out, &card.images)
}

pub fn failed_check(notes: &str) -> String {
    format!("A separate checker turned your card down. Fix this, test it, commit, and hand it in again:\n\n{notes}")
}

pub fn left_uncommitted(files: &str) -> String {
    format!("You handed the card in with these files uncommitted. Commit what belongs to the card, clean up what doesn't, then call finish again:\n\n{files}")
}

pub fn conflict(base: &str, files: &str) -> String {
    format!("Your card was accepted, but {base} has moved on and merging clashes in the files below. Merge {base} into your branch, resolve the clashes so both changes survive, test, commit, and call finish again:\n\n{files}")
}

#[cfg(test)]
mod tests;
