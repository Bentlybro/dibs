//! The planner chat, against a stand-in for Claude.

mod support;

use dibs_core::Speaker;
use support::Bench;

fn session(b: &Bench) -> Option<String> {
    b.store.project(b.project.id).unwrap().planner_session
}

#[test]
fn answers_and_keeps_its_session() {
    let b = Bench::new("chat");
    let p = b.project.id;
    b.store.tell_planner(p, "one", &["C:/shot.png".into()]).unwrap();
    let lines = b.chat_until(|l| l.len() == 2);
    assert_eq!((lines[0].who, lines[0].sent), (Speaker::You, true));
    assert_eq!(lines[1].who, Speaker::Planner);
    assert!(lines[1].text.starts_with("heard: one") && lines[1].text.contains("C:/shot.png"));

    let first = session(&b).unwrap();
    b.store.tell_planner(p, "two", &[]).unwrap();
    b.chat_until(|l| l.len() == 4);
    assert_eq!(session(&b).unwrap(), first, "it remembers the chat");
}

#[test]
fn stop_ends_the_reply_and_the_next_message_works() {
    let b = Bench::new("chat-stop");
    let p = b.project.id;
    b.store.tell_planner(p, "SLEEP", &[]).unwrap();
    b.chat_until(|l| l[0].sent);
    assert!(b.runner().planner(p).is_some());
    // Written meanwhile, so it waits its turn.
    b.store.tell_planner(p, "next", &[]).unwrap();
    b.runner().stop_planner(p);
    let lines = b.chat_until(|l| l.len() == 4);
    assert_eq!(lines[2].who, Speaker::Problem);
    assert_eq!(lines[3].text, "heard: next");
}

#[test]
fn a_saved_session_is_continued_as_a_copy() {
    let b = Bench::new("chat-copy");
    let p = b.project.id;
    b.store.restart_chat(p, Some("mine")).unwrap();
    b.store.tell_planner(p, "hi", &[]).unwrap();
    b.chat_until(|l| l.len() == 2);
    assert_eq!(session(&b).as_deref(), Some("copy-of-mine"));
    b.store.tell_planner(p, "again", &[]).unwrap();
    b.chat_until(|l| l.len() == 4);
    assert_eq!(session(&b).as_deref(), Some("copy-of-mine"), "copied once, not every time");
}

#[test]
fn a_lost_session_starts_a_new_one_with_your_message() {
    let b = Bench::new("chat-gone");
    let p = b.project.id;
    b.store.restart_chat(p, Some("gone")).unwrap();
    b.store.tell_planner(p, "still here?", &[]).unwrap();
    let lines = b.chat_until(|l| l.len() == 3);
    assert_eq!(lines[1].who, Speaker::Problem);
    assert_eq!(lines[2].text, "heard: still here?");
}
