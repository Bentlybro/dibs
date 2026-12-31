//! What the phone can do, and what it can't.

use std::fs;

use dibs_core::{Mode, NewCard, Speaker, Status};
use serde_json::json;

use crate::common::{paired, project};

#[test]
fn a_question_is_answered_with_one_press() {
    let (store, p) = project("question");
    let phone = paired(&store);
    let choices = ["Red".to_string(), "Blue".to_string()];
    let (first, second) = (store.ask(p.id, "Which colour?", &choices).unwrap(), store.ask(p.id, "How big?", &[]).unwrap());

    let (_, look) = phone.get("/board");
    let mine = look["board"]["projects"].as_array().unwrap().iter().find(|x| x["id"] == p.id).unwrap().clone();
    assert_eq!(mine["questions"][0]["choices"], json!(choices));

    assert_eq!(phone.post("/act", json!({ "key": "q1", "do": "answer", "question": first, "text": "Blue" })).0, 200);
    assert_eq!(phone.post("/act", json!({ "key": "q2", "do": "skip", "question": second, "project": p.id })).0, 200);
    assert!(store.questions(p.id).unwrap().is_empty());
    assert!(store.chat(p.id).unwrap().iter().any(|l| l.who == Speaker::You && l.text.ends_with("Blue")));
    assert_eq!(phone.post("/act", json!({ "key": "q3", "do": "answer", "question": first, "text": "Red" })).0, 400);
}

#[test]
fn several_cards_move_together() {
    let (store, p) = project("together");
    let phone = paired(&store);
    let add = |t: &str| store.add_card(p.id, &NewCard { title: t.into(), ..Default::default() }, "test").unwrap().id;
    let ids = [add("one"), add("two"), add("three")];
    let go = |key: &str, cards: &[i64], to: &str| phone.post("/act", json!({ "key": key, "do": "move_together", "cards": cards, "to": to })).0;
    assert_eq!(go("m1", &ids[..2], "todo"), 200);
    let status = || store.cards(p.id).unwrap().iter().map(|c| c.status).collect::<Vec<_>>();
    assert_eq!(status(), [Status::Todo, Status::Todo, Status::Idea]);
    assert_eq!(go("m2", &ids, "done"), 400, "only workers finish cards");
    assert_eq!(status(), [Status::Todo, Status::Todo, Status::Idea]);
}

#[test]
fn settings_change_only_what_was_sent() {
    let (store, p) = project("settings");
    let phone = paired(&store);
    let (_, before) = phone.get(&format!("/project/{}/settings", p.id));
    assert_eq!((before["auto_accept"].as_bool(), before["mode"].as_str()), (Some(false), Some("shared")));

    let change = json!({ "key": "s1", "do": "settings", "project": p.id, "auto_accept": true, "notes": "Run the tests." });
    assert_eq!(phone.post("/act", change).0, 200);
    let after = store.project(p.id).unwrap();
    assert!(after.auto_accept);
    assert_eq!((after.notes.as_str(), &after.model, after.mode), ("Run the tests.", &p.model, Mode::Shared));

    for (key, bad) in [("s2", json!({ "model": "--dangerous" })), ("s3", json!({ "docs": "Z:/not/here" })), ("s4", json!({ "mode": "worktree" }))] {
        let mut change = json!({ "key": key, "do": "settings", "project": p.id });
        change.as_object_mut().unwrap().extend(bad.as_object().unwrap().clone());
        assert_eq!(phone.post("/act", change).0, 400, "{bad}");
    }
    assert_eq!(store.project(p.id).unwrap().model, p.model);
}

#[test]
fn projects_come_and_go() {
    let (store, p) = project("comes");
    let phone = paired(&store);
    let there = || store.projects().unwrap().iter().any(|x| x.id == p.id);
    assert_eq!(phone.post("/act", json!({ "key": "r1", "do": "remove_project", "project": p.id })).0, 200);
    assert!(!there());
    assert_eq!(phone.post("/act", json!({ "key": "r2", "do": "add_project", "path": p.path })).0, 200);
    assert!(there(), "it comes back with its cards");
    assert_eq!(phone.post("/act", json!({ "key": "r3", "do": "add_project", "path": "Z:/not/here" })).0, 400);
}

#[test]
fn only_a_session_of_this_folder_can_be_continued() {
    let (store, p) = project("session");
    let phone = paired(&store);
    let go = json!({ "key": "c1", "do": "continue_session", "project": p.id, "session": "--resume-something" });
    assert_eq!(phone.post("/act", go).0, 400);
    assert!(store.project(p.id).unwrap().planner_session.is_none());
}

#[test]
fn folders_can_be_looked_through() {
    let (store, p) = project("folders");
    let phone = paired(&store);
    fs::create_dir_all(format!("{}/inner", p.path)).unwrap();
    fs::write(format!("{}/secret.txt", p.path), "x").unwrap();
    let (code, inside) = phone.get(&format!("/folders?at={}", p.path.replace('\\', "/").replace(' ', "%20")));
    assert_eq!(code, 200, "{inside}");
    assert_eq!(inside["folders"].as_array().unwrap().len(), 1, "folders only, no files");
    assert_eq!(inside["folders"][0]["name"], "inner");
    assert!(!phone.get("/folders").1["folders"].as_array().unwrap().is_empty());
}

#[test]
fn a_try_out_is_reported_on_or_finished() {
    let (store, p) = project("try");
    let phone = paired(&store);
    let new = NewCard { title: "Walk around".into(), ready: true, try_out: true, ..Default::default() };
    let id = store.add_card(p.id, &new, "test").unwrap().id;
    store.offer_try_outs().unwrap();
    let look = || phone.get(&format!("/card/{id}")).1;
    assert_eq!((look()["state"].as_str(), look()["try_out"].as_bool(), look()["can_accept"].as_bool()), (Some("Try it out"), Some(true), Some(true)));
    assert_eq!(phone.post("/act", json!({ "key": "t1", "do": "reply", "card": id, "text": "too dark" })).0, 200);
    assert_eq!(look()["status"], "needs_you");
    assert!(store.chat(p.id).unwrap().iter().any(|l| l.text.ends_with("too dark")));
}
