//! The tools as Claude sees them: JSON lines in, JSON lines out.

use dibs_core::{Project, Status, Store};
use dibs_mcp::{Role, serve};
use serde_json::{Value, json};

fn board(name: &str) -> (Store, Project) {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join("mcp").join(name);
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("project")).unwrap();
    let store = Store::open(&dir.join("board.db")).unwrap();
    let project = store.add_project(&dir.join("project")).unwrap();
    (store, project)
}

fn send(store: &Store, role: Role, method: &str, params: Value) -> Value {
    let line = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params }).to_string();
    let mut out = Vec::new();
    serve(store, role, line.as_bytes(), &mut out).unwrap();
    serde_json::from_slice::<Value>(&out).unwrap()["result"].clone()
}

/// The tool's text, or its error text.
fn call(store: &Store, role: Role, name: &str, args: Value) -> Result<String, String> {
    let r = send(store, role, "tools/call", json!({ "name": name, "arguments": args }));
    let text = r["content"][0]["text"].as_str().unwrap().to_string();
    if r["isError"] == true { Err(text) } else { Ok(text) }
}

#[test]
fn each_role_gets_only_its_tools() {
    let (store, p) = board("roles");
    let names = |role| -> Vec<String> {
        let r = send(&store, role, "tools/list", json!({}));
        r["tools"].as_array().unwrap().iter().map(|t| t["name"].as_str().unwrap().to_string()).collect()
    };
    assert_eq!(names(Role::Checker { card: 1 }), ["pass", "fail", "read_card"]);
    assert_eq!(names(Role::Worker { card: 1 }), ["progress", "finish", "ask", "add_idea", "read_card"]);
    assert!(names(Role::Planner { project: p.id }).contains(&"add_cards".to_string()));
    assert!(call(&store, Role::Worker { card: 1 }, "pass", json!({ "notes": "x" })).is_err());
}

#[test]
fn planner_files_cards_in_order() {
    let (store, p) = board("plan");
    let me = Role::Planner { project: p.id };
    let cards = json!({ "cards": [
        { "title": "One", "body": "b", "done_when": "d", "background": "none", "ready": true },
        { "title": "Two", "body": "b", "done_when": "d", "background": "none", "ready": true, "after": [0], "uses": ["Unity"] },
        { "title": "Maybe", "body": "b", "ready": false },
    ]});
    call(&store, me, "add_cards", cards).unwrap();
    let got = store.cards(p.id).unwrap();
    assert_eq!(got[1].depends_on, [got[0].id]);
    assert_eq!(got[1].uses, ["unity"]);
    assert_eq!(got[2].status, Status::Idea);

    // Going round in a circle would leave both cards stuck forever.
    let e = call(&store, me, "edit_card", json!({ "id": got[0].id, "depends_on": [got[1].id] })).unwrap_err();
    assert!(e.contains("neither could start"), "{e}");
}

#[test]
fn one_bad_card_adds_none() {
    let (store, p) = board("atomic");
    let cards = json!({ "cards": [
        { "title": "Fine", "body": "b", "ready": false },
        { "title": "Bad", "body": "b", "ready": false, "depends_on": [999] },
    ]});
    assert!(call(&store, Role::Planner { project: p.id }, "add_cards", cards).is_err());
    assert!(store.cards(p.id).unwrap().is_empty());
}

#[test]
fn started_cards_are_off_limits() {
    let (store, p) = board("started");
    let me = Role::Planner { project: p.id };
    call(&store, me, "add_cards", json!({ "cards": [{ "title": "One", "body": "b", "done_when": "d", "background": "none", "ready": true }] })).unwrap();
    let id = store.cards(p.id).unwrap()[0].id;
    assert!(call(&store, Role::Worker { card: id }, "finish", json!({ "text": "x" })).is_err(), "nobody is working on it");
    assert!(store.claim(id).unwrap());
    assert!(!store.claim(id).unwrap(), "only one worker gets it");
    assert!(call(&store, me, "edit_card", json!({ "id": id, "title": "New" })).is_err());
    assert!(call(&store, me, "move_card", json!({ "id": id, "to": "archived" })).is_err());
    assert!(call(&store, me, "move_card", json!({ "id": id, "to": "done" })).is_err());
    call(&store, Role::Worker { card: id }, "finish", json!({ "text": "x" })).unwrap();
}

#[test]
fn a_session_files_cards_and_does_them() {
    let (store, p) = board("session");
    let me = Role::Session { project: p.id };
    let one = json!({ "cards": [{ "title": "One", "body": "b", "done_when": "d", "background": "none", "ready": true }] });
    call(&store, me, "add_cards", one).unwrap();
    let id = store.cards(p.id).unwrap()[0].id;
    assert!(call(&store, me, "hand_in_card", json!({ "id": id, "text": "done" })).is_err(), "not taken yet");
    call(&store, me, "take_card", json!({ "id": id })).unwrap();
    assert_eq!(store.card(id).unwrap().status, Status::Doing);
    call(&store, me, "hand_in_card", json!({ "id": id, "text": "done" })).unwrap();
    assert_eq!(store.card(id).unwrap().summary, "done");
    assert!(call(&store, me, "list_cards", json!({})).unwrap().contains("handed in"));
    // The planner only plans.
    assert!(call(&store, Role::Planner { project: p.id }, "take_card", json!({ "id": id })).is_err());
}

#[test]
fn a_wrong_picture_path_is_caught() {
    let (store, p) = board("pictures");
    let bad = json!({ "cards": [{ "title": "One", "body": "b", "ready": false, "images": ["C:/nope.png"] }] });
    assert!(call(&store, Role::Planner { project: p.id }, "add_cards", bad).unwrap_err().contains("nope.png"));
    assert!(store.cards(p.id).unwrap().is_empty());
}

#[test]
fn a_worker_can_rename_a_card_whose_job_changed() {
    let (store, p) = board("rename");
    let new = dibs_core::NewCard { title: "Add MIT license".into(), ready: true, ..Default::default() };
    let id = store.add_card(p.id, &new, "test").unwrap().id;
    store.claim(id).unwrap();
    let me = Role::Worker { card: id };
    call(&store, me, "finish", json!({ "text": "done" })).unwrap();
    assert_eq!(store.card(id).unwrap().title, "Add MIT license");
    call(&store, me, "finish", json!({ "text": "done", "title": "Add Apache license" })).unwrap();
    assert_eq!(store.card(id).unwrap().title, "Add Apache license");
}

#[test]
fn a_reply_lost_in_a_crash_is_owned_up_to_once() {
    let (store, p) = board("lost");
    store.tell_planner(p.id, "hello", &[]).unwrap();
    store.note_lost_replies().unwrap();
    assert_eq!(store.chat(p.id).unwrap().len(), 1, "it never went out, so it is still waiting");
    store.mark_sent(p.id, store.chat(p.id).unwrap()[0].id).unwrap();
    store.note_lost_replies().unwrap();
    store.note_lost_replies().unwrap();
    assert_eq!(store.chat(p.id).unwrap().len(), 2);

    store.planner_line(p.id, dibs_core::Speaker::Planner, "hi").unwrap();
    store.note_lost_replies().unwrap();
    assert_eq!(store.chat(p.id).unwrap().len(), 3, "an answered chat is left alone");
}

#[test]
fn a_checker_may_call_its_notes_text() {
    let (store, p) = board("verdict");
    let new = dibs_core::NewCard { title: "x".into(), ready: true, ..Default::default() };
    let id = store.add_card(p.id, &new, "test").unwrap().id;
    store.claim(id).unwrap();
    call(&store, Role::Checker { card: id }, "pass", json!({ "text": "looks right" })).unwrap();
}

#[test]
fn a_new_project_uses_an_exact_claude() {
    let (_, p) = board("claude");
    assert_eq!((p.model.as_str(), p.effort.as_str()), ("claude-opus-5-6", "medium"));
}

#[test]
fn the_same_idea_is_filed_once() {
    let (store, p) = board("twice");
    let new = dibs_core::NewCard { title: "Build the menu".into(), ready: true, ..Default::default() };
    let me = Role::Worker { card: store.add_card(p.id, &new, "test").unwrap().id };
    let idea = |title: &str, anyway: bool| call(&store, me, "add_idea", json!({ "title": title, "anyway": anyway })).unwrap();
    let count = || store.cards(p.id).unwrap().len();
    idea("Remove stray scratch note from the README intro", false);
    assert!(idea("Remove stray \"scratch note, not committed\" line from README", false).contains("Not filed"));
    assert_eq!(count(), 2);
    idea("Add a quest undo command", false);
    idea("Fix the spelling in the README", false);
    assert_eq!(count(), 4, "different ideas are not held back");
    idea("Remove the stray scratch note", true);
    assert_eq!(count(), 5);
}

#[test]
fn a_removed_project_comes_back_with_its_cards() {
    let (store, p) = board("hide");
    store.add_card(p.id, &dibs_core::NewCard { title: "Keep me".into(), ready: true, ..Default::default() }, "test").unwrap();
    store.set_running(p.id, true).unwrap();
    store.hide_project(p.id).unwrap();
    assert!(store.projects().unwrap().is_empty() && store.runnable().unwrap().is_empty());
    let back = store.add_project(std::path::Path::new(&p.path)).unwrap();
    assert_eq!((back.id, back.running), (p.id, false));
    assert_eq!((store.projects().unwrap().len(), store.cards(p.id).unwrap().len()), (1, 1));
}

#[test]
fn a_card_keeps_your_exact_words() {
    let (store, p) = board("said");
    store.tell_planner(p.id, "ugh the MENU is tiny, make it bigger!\nalso like. maybe sounds?", &[]).unwrap();
    store.mark_sent(p.id, i64::MAX).unwrap();
    store.planner_line(p.id, dibs_core::Speaker::Planner, "On it").unwrap();
    store.tell_planner(p.id, "not seen yet", &[]).unwrap();
    let add = |role, title: &str, said: Value| {
        call(&store, role, "add_cards", json!({ "cards": [{ "title": title, "body": "b", "ready": false, "said": said }] })).unwrap();
        store.cards(p.id).unwrap().pop().unwrap().said
    };
    let window = Role::Chat { project: p.id };
    assert_eq!(add(window, "a", json!(["The menu is tiny. Make it bigger"])), "the MENU is tiny, make it bigger!");
    // Made up or missing: everything you wrote, and only what it has read.
    let all = "ugh the MENU is tiny, make it bigger!\nalso like. maybe sounds?";
    assert_eq!(add(window, "b", json!(["The person wants a large menu"])), all);
    assert_eq!(add(window, "c", json!([])), all);
    let old = json!({ "cards": [{ "title": "e", "body": "b", "ready": false }] });
    assert!(call(&store, window, "add_cards", old).unwrap_err().contains("ToolSearch"));
    // From a terminal there is nothing to check against.
    assert_eq!(add(Role::Planner { project: p.id }, "d", json!(["typed elsewhere"])), "typed elsewhere");

    // Writing up a rough idea changes the task, never your words.
    let rough = store.add_card(p.id, &dibs_core::NewCard::from_thought("boss fight thing idk"), "you").unwrap();
    assert!(rough.is_rough());
    call(&store, window, "edit_card", json!({ "id": rough.id, "body": "Add a boss fight.", "said": ["nope"] })).unwrap();
    let c = store.card(rough.id).unwrap();
    assert!(!c.is_rough());
    assert_eq!((c.body.as_str(), c.said.as_str()), ("Add a boss fight.", "boss fight thing idk"));
}

#[test]
fn a_wrong_doc_path_is_caught() {
    let (store, p) = board("guides");
    let doc = std::path::Path::new(&p.path).join("guide.md");
    std::fs::write(&doc, "x").unwrap();
    let card = |g: &str| json!({ "cards": [{ "title": "One", "body": "b", "ready": false, "said": [], "guides": [g] }] });
    let me = Role::Chat { project: p.id };
    assert!(call(&store, me, "add_cards", card("guide.md")).unwrap_err().contains("full path"));
    call(&store, me, "add_cards", card(doc.to_str().unwrap())).unwrap();
    assert_eq!(store.cards(p.id).unwrap()[0].guides, [doc.to_str().unwrap()]);
}

#[test]
fn nothing_goes_to_todo_without_background() {
    let (store, p) = board("background");
    let me = Role::Chat { project: p.id };
    let card = |ready: bool, bg: &str| json!({ "cards": [{ "title": "One", "body": "b", "done_when": "d", "said": [], "ready": ready, "background": bg }] });
    assert!(call(&store, me, "add_cards", card(true, " ")).unwrap_err().contains("background"));
    assert!(store.cards(p.id).unwrap().is_empty());
    call(&store, me, "add_cards", card(false, "")).unwrap();
    let id = store.cards(p.id).unwrap()[0].id;
    let todo = json!({ "id": id, "to": "todo" });
    assert!(call(&store, me, "move_card", todo.clone()).unwrap_err().contains("background"));
    call(&store, me, "edit_card", json!({ "id": id, "background": "Blue looked bad." })).unwrap();
    call(&store, me, "move_card", todo).unwrap();
    assert!(call(&store, me, "edit_card", json!({ "id": id, "background": "" })).is_err());
    assert_eq!(store.card(id).unwrap().background, "Blue looked bad.");
}

#[test]
fn the_board_writes_receipts_for_what_the_planner_did() {
    let (store, p) = board("receipts");
    let me = Role::Chat { project: p.id };
    store.tell_planner(p.id, "do things", &[]).unwrap();
    store.mark_sent(p.id, 1).unwrap();
    let card = |title: &str, ready: bool, after: Value| json!({ "title": title, "body": "b", "done_when": "d", "background": "none", "said": [], "ready": ready, "after": after });
    call(&store, me, "add_cards", json!({ "cards": [card("One", true, json!([])), card("Two", true, json!([0]))] })).unwrap();
    call(&store, me, "add_cards", json!({ "cards": [card("Three", true, json!([])), card("Maybe", false, json!([]))] })).unwrap();
    let e = call(&store, me, "add_cards", json!({ "cards": [card("Bad", true, json!([1])), card("Lost", true, json!([]))] })).unwrap_err();
    assert!(e.contains("None of this call was added"), "{e}");
    call(&store, me, "move_card", json!({ "id": 1, "to": "archived" })).unwrap();
    call(&store, me, "move_card", json!({ "id": 2, "to": "archived" })).unwrap();
    call(&store, me, "list_cards", json!({})).unwrap();
    store.planner_finished(p.id).unwrap();

    let said: Vec<String> = store.chat(p.id).unwrap().into_iter().filter(|l| l.who == dibs_core::Speaker::Board).map(|l| l.text).collect();
    assert_eq!(said[0], "Added to Todo\n- #1 One\n- #2 Two\n- #3 Three", "the same thing twice is one receipt");
    assert_eq!(said[1], "Added to Ideas\n- #4 Maybe");
    assert!(said[2].starts_with("A batch of 2 cards was not added\n"), "{}", said[2]);
    assert_eq!(said[3], "Archived\n- #1 One\n- #2 Two");
    assert!(said[4].starts_with("Planner finished\n4 cards added: 3 in Todo, 1 in Ideas."), "{}", said[4]);
    assert_eq!(said.len(), 5);
}

#[test]
fn the_planner_asks_under_needs_you() {
    let (store, p) = board("ask");
    let me = Role::Chat { project: p.id };
    let ask = json!({ "question": "Start in the cryo room?", "choices": ["Yes", "No"] });
    call(&store, me, "ask_person", ask.clone()).unwrap();
    assert!(call(&store, me, "ask_person", ask.clone()).is_err(), "not twice");
    assert!(call(&store, me, "list_cards", json!({})).unwrap().contains("question 1: Start in the cryo room?"));
    call(&store, me, "close_question", json!({ "id": 1 })).unwrap();
    assert!(store.questions(p.id).unwrap().is_empty());
    // A planner in a terminal would never hear the answer.
    assert!(call(&store, Role::Planner { project: p.id }, "ask_person", ask).is_err());
}

#[test]
fn things_to_try_hold_nothing_up() {
    let (store, p) = board("try");
    let me = Role::Chat { project: p.id };
    let card = |title: &str, more: Value| {
        let mut c = json!({ "title": title, "body": "b", "done_when": "d", "background": "none", "said": [], "ready": true });
        c.as_object_mut().unwrap().extend(more.as_object().unwrap().clone());
        c
    };
    let try_it = json!({ "title": "Walk around", "body": "Put it on.", "done_when": "- smooth?", "said": [], "ready": true, "try_out": true, "after": [0] });
    let e = call(&store, me, "add_cards", json!({ "cards": [card("Map", json!({})), try_it, card("Next", json!({ "after": [1] }))] })).unwrap_err();
    assert!(e.contains("no card waits for one"), "{e}");
    call(&store, me, "add_cards", json!({ "cards": [card("Map", json!({})), try_it] })).unwrap();
    assert!(store.chat(p.id).unwrap().iter().any(|l| l.text == "Added for you to try\n- #2 Walk around"), "{:?}", store.chat(p.id));

    // It shows up once the map is done, not before.
    store.offer_try_outs().unwrap();
    assert_eq!(store.card(2).unwrap().status, Status::Todo);
    assert!(!store.claim(2).unwrap() && store.take(2).is_err(), "nobody else does it");
    assert!(store.claim(1).unwrap());
    store.finish(1).unwrap();
    store.offer_try_outs().unwrap();
    let shown = store.card(2).unwrap();
    assert_eq!((shown.status, shown.call(), shown.can_accept()), (Status::NeedsYou, "Try it out", true));

    // The words can still change; the planner can't answer for the person.
    call(&store, me, "edit_card", json!({ "id": 2, "done_when": "- smooth?\n- steps?" })).unwrap();
    assert!(call(&store, me, "edit_card", json!({ "id": 2, "depends_on": [1] })).is_err());
    assert!(call(&store, me, "reply_to_card", json!({ "id": 2, "text": "fine" })).is_err());

    store.reply(2, "I fall through the floor").unwrap();
    assert_eq!(store.card(2).unwrap().status, Status::NeedsYou, "you can go on trying");
    let told = store.chat(p.id).unwrap().pop().unwrap();
    assert!(!told.sent && told.text == "**Trying out #2: Walk around**\nI fall through the floor", "{}", told.text);
}

#[test]
fn a_card_turned_into_a_try_out_frees_the_rest() {
    let (store, p) = board("try-later");
    let me = Role::Planner { project: p.id };
    let card = |t: &str, after: &[i64]| json!({ "title": t, "body": "b", "done_when": "d", "background": "none", "ready": true, "after": after });
    call(&store, me, "add_cards", json!({ "cards": [card("They test it", &[]), card("Next", &[0])] })).unwrap();
    store.set_running(p.id, true).unwrap();
    let ready = || store.runnable().unwrap().iter().map(|c| c.id).collect::<Vec<_>>();
    assert_eq!(ready(), [1]);
    call(&store, me, "edit_card", json!({ "id": 1, "try_out": true })).unwrap();
    assert_eq!(ready(), [2]);
}
