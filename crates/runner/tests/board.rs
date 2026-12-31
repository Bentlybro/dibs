//! Whole cards, start to finish, against real git and a stand-in for Claude.

mod support;

use std::fs;

use dibs_core::{NeedsReason, Status};
use support::{Bench, git};

#[test]
fn builds_checks_waits_then_merges() {
    let b = Bench::new("happy");
    let id = b.card("WRITE a.txt");
    b.until(id, |c| c.reason == Some(NeedsReason::Review));
    assert_eq!((b.card_now(id).lines_added, b.card_now(id).lines_removed), (1, 0));
    assert!(!b.dir.join("a.txt").exists(), "nothing lands before you accept");
    let tree = b.card_now(id).worktree.unwrap();

    b.accept(id);
    b.until(id, |c| c.status == Status::Done);
    b.until(id, |c| c.worktree.is_none());
    assert!(b.dir.join("a.txt").exists());
    assert!(!std::path::Path::new(&tree).exists());
    // The branch goes last, just after the worktree.
    b.until(id, |_| git(&b.dir, &["branch", "--list", "dibs/*"]).is_empty());
}

#[test]
fn a_question_waits_for_your_answer() {
    let b = Bench::new("ask");
    let id = b.card("ASK WRITE a.txt");
    let asked = b.until(id, |c| c.reason == Some(NeedsReason::Question));
    assert_eq!(asked.summary, "which?");
    b.store.reply(id, "the blue one").unwrap();
    let done = b.until(id, |c| c.reason == Some(NeedsReason::Review));
    assert_eq!(asked.session_id, done.session_id, "same session is resumed");
    assert!(b.prompts(id).iter().any(|p| p == "the blue one"));
}

#[test]
fn a_failed_check_goes_back_once() {
    let b = Bench::new("bounce");
    let id = b.card("BAD_ONCE WRITE a.txt");
    assert_eq!(b.until(id, |c| c.status == Status::NeedsYou).reason, Some(NeedsReason::Review));
    let id = b.card("BAD_ALWAYS WRITE b.txt");
    let c = b.until(id, |c| c.status == Status::NeedsYou);
    assert_eq!((c.reason, c.bounces), (Some(NeedsReason::Stuck), 1));
    assert!(c.can_accept(), "you can overrule the checker");
}

#[test]
fn silence_and_loose_files_get_a_nudge() {
    let b = Bench::new("nudge");
    let id = b.card("FORGET WRITE a.txt");
    assert_eq!(b.until(id, |c| c.status == Status::NeedsYou).reason, Some(NeedsReason::Review));
    let id = b.card("SILENT");
    let c = b.until(id, |c| c.status == Status::NeedsYou);
    assert_eq!((c.reason, c.nudges), (Some(NeedsReason::Stuck), 2));
}

#[test]
fn clashing_cards_go_back_to_be_resolved() {
    let b = Bench::new("clash");
    let (x, y) = (b.card("WRITE same.txt"), b.card("WRITE same.txt"));
    for id in [x, y] {
        b.until(id, |c| c.reason == Some(NeedsReason::Review));
    }
    b.accept(x);
    b.until(x, |c| c.status == Status::Done);
    b.accept(y);
    // The worker may be done again before we look, so wait for what stays written down.
    b.until_event(y, "Worker resumed");
    assert_eq!(git(&b.dir, &["status", "--porcelain"]), "", "the clash was undone");
    b.until(y, |c| c.reason == Some(NeedsReason::Review));
    b.accept(y);
    b.until(y, |c| c.status == Status::Done);
    assert_eq!(fs::read_to_string(b.dir.join("same.txt")).unwrap().trim(), "both");
}

#[test]
fn stop_really_stops_and_can_resume() {
    let b = Bench::new("stop");
    let id = b.card("SLEEP WRITE a.txt");
    b.until(id, |c| c.session_id.is_some());
    b.runner().stop_card(id);
    b.until(id, |c| c.reason == Some(NeedsReason::Stopped));
    b.store.reply(id, "carry on").unwrap();
    b.until(id, |c| c.reason == Some(NeedsReason::Review));
}

#[test]
fn a_program_left_running_does_not_hang_the_card() {
    let b = Bench::new("linger");
    let id = b.card("LINGER WRITE a.txt");
    b.until(id, |c| c.reason == Some(NeedsReason::Review));
}

#[test]
fn dependent_cards_wait_for_done() {
    let b = Bench::new("deps");
    let first = b.card("WRITE a.txt");
    let second = b.card_after("WRITE b.txt", first);
    b.until(first, |c| c.reason == Some(NeedsReason::Review));
    std::thread::sleep(std::time::Duration::from_secs(2));
    assert_eq!(b.card_now(second).status, Status::Todo);
    b.accept(first);
    b.until(second, |c| c.reason == Some(NeedsReason::Review));
}

#[test]
fn plain_folders_work_in_place() {
    let b = Bench::plain("plain");
    let id = b.card("nothing to write");
    let c = b.until(id, |c| c.reason == Some(NeedsReason::Review));
    assert!(c.worktree.is_none());
    b.accept(id);
    b.until(id, |c| c.status == Status::Done);
}

#[test]
fn a_card_your_session_takes_is_left_alone_then_checked() {
    let b = Bench::new("held");
    b.store.set_running(b.project.id, false).unwrap();
    let id = b.card("WRITE a.txt");
    b.store.take(id).unwrap();
    assert!(b.store.take(id).is_err(), "only once");
    b.store.set_running(b.project.id, true).unwrap();
    // Workers do other cards meanwhile, and not this one.
    let other = b.card("WRITE b.txt");
    b.until(other, |c| c.reason == Some(NeedsReason::Review));
    let held = b.card_now(id);
    assert!(held.held && held.status == Status::Doing && b.prompts(id).is_empty());

    b.store.hand_in(id, "did it myself").unwrap();
    let c = b.until(id, |c| c.reason == Some(NeedsReason::Review));
    assert!(c.worktree.is_none(), "it was done in the project folder");
    b.accept(id);
    b.until(id, |c| c.status == Status::Done);
}

#[test]
fn a_taken_card_can_go_back_to_the_workers() {
    let b = Bench::new("held-back");
    b.store.set_running(b.project.id, false).unwrap();
    let id = b.card("WRITE a.txt");
    b.store.take(id).unwrap();
    b.store.give_back(id).unwrap();
    b.store.set_running(b.project.id, true).unwrap();
    let c = b.until(id, |c| c.reason == Some(NeedsReason::Review));
    assert!(c.worktree.is_some(), "a worker did it in its own copy");
}

#[test]
fn workers_and_checkers_are_shown_the_pictures() {
    let b = Bench::new("pictures");
    let new = dibs_core::NewCard {
        title: "x".into(),
        body: "WRITE a.txt".into(),
        ready: true,
        images: vec!["C:/shot.png".into()],
        ..Default::default()
    };
    let id = b.store.add_card(b.project.id, &new, "test").unwrap().id;
    b.until(id, |c| c.reason == Some(NeedsReason::Review));
    let prompts = b.prompts(id);
    assert_eq!(prompts.len(), 2);
    assert!(prompts.iter().all(|p| p.contains("C:/shot.png")), "{prompts:#?}");
}

#[test]
fn your_own_loose_edits_are_safe_and_the_card_says_why_it_waits() {
    let b = Bench::new("loose");
    let id = b.card("WRITE readme.txt");
    b.until(id, |c| c.reason == Some(NeedsReason::Review));
    fs::write(b.dir.join("readme.txt"), "my own words\n").unwrap();
    b.accept(id);
    let c = b.until(id, |c| !c.merge_problem.is_empty());
    assert!(c.merge_problem.contains("in readme.txt."), "{}", c.merge_problem);
    assert_eq!(c.status, Status::NeedsYou);
    assert_eq!(fs::read_to_string(b.dir.join("readme.txt")).unwrap(), "my own words\n");

    git(&b.dir, &["checkout", "--", "readme.txt"]);
    b.accept(id);
    let c = b.until(id, |c| c.status == Status::Done);
    assert!(c.merge_problem.is_empty());
}

#[test]
fn a_try_out_comes_to_you_without_a_worker() {
    let b = Bench::new("try");
    let work = b.card("WRITE a.txt");
    let new = dibs_core::NewCard { title: "Look at it".into(), try_out: true, ready: true, depends_on: vec![work], ..Default::default() };
    let id = b.store.add_card(b.project.id, &new, "test").unwrap().id;
    b.until(work, |c| c.reason == Some(NeedsReason::Review));
    assert_eq!(b.card_now(id).status, Status::Todo, "nothing to try yet");
    b.accept(work);
    let shown = b.until(id, |c| c.status == Status::NeedsYou);
    assert!(shown.session_id.is_none() && b.prompts(id).is_empty());
    b.accept(id);
    b.until(id, |c| c.status == Status::Done);
}

#[test]
fn says_so_when_auto_mode_is_off() {
    let b = Bench::new("no-auto");
    fs::write(b.dir.join("ask-first.txt"), "x").unwrap();
    git(&b.dir, &["add", "-A"]);
    git(&b.dir, &["commit", "-qm", "ask"]);
    let id = b.card("WRITE a.txt");
    let c = b.until(id, |c| c.status == Status::NeedsYou);
    assert_eq!(c.reason, Some(NeedsReason::Stuck));
    assert!(c.summary.contains("auto mode"), "{}", c.summary);
}
