//! Two PCs: a real dibs link, and this side of it, over the real encryption.

use std::{
    fs,
    path::Path,
    sync::{Mutex, OnceLock},
    time::{Duration, Instant},
};

use dibs_core::{NewCard, Project, Status, Store, paths, snapshot::Mirror};
use dibs_link::{Invite, Link, Pc, State, Wire, Words};
use dibs_remote::Remote;
use dibs_runner::Runner;
use serde_json::json;

fn far() -> &'static (Runner, Mutex<Remote>) {
    static FAR: OnceLock<(Runner, Mutex<Remote>)> = OnceLock::new();
    FAR.get_or_init(|| {
        let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join("link");
        let _ = fs::remove_dir_all(&home);
        // SAFETY: runs once, before any other thread of ours reads the environment.
        unsafe { std::env::set_var("DIBS_HOME", &home) };
        let runner = Runner::start(paths::db_file()).unwrap();
        let remote = Remote::start_at(paths::db_file(), runner.handle(), ([127, 0, 0, 1], 0).into()).unwrap();
        (runner, Mutex::new(remote))
    })
}

fn project(name: &str) -> (Store, Project) {
    far();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("link-folders").join(name);
    fs::create_dir_all(&dir).unwrap();
    let store = Store::open(&paths::db_file()).unwrap();
    let p = store.add_project(&dir).unwrap();
    (store, p)
}

/// One at a time: there is only one code on screen.
fn paired() -> Pc {
    let remote = far().1.lock().unwrap();
    let mut invite = Invite::parse(&remote.open_pairing()).unwrap();
    invite.addresses = vec!["127.0.0.1".into()];
    let pc = Wire::pair(&invite, "Test PC").unwrap();
    let again = Wire::pair(&invite, "Second").unwrap_err();
    assert!(again.to_string().contains("has been used"), "{again}");
    pc
}

fn until(link: &Link, what: &str, good: impl Fn(&Mirror) -> bool) -> Mirror {
    let start = Instant::now();
    loop {
        if let Some(m) = link.news().filter(&good) {
            return m;
        }
        assert!(start.elapsed() < Duration::from_secs(20), "no {what}, {:?}", link.state());
        std::thread::sleep(Duration::from_millis(20));
    }
}

#[test]
fn the_board_over_there_is_seen_and_worked_from_here() {
    let (store, p) = project("board");
    let link = Link::start(&paired(), || {}).unwrap();
    until(&link, "project", |m| m.board.projects.iter().any(|x| x.id == p.id));
    assert_eq!(link.state(), State::Online);

    link.open(Some(p.id), None);
    link.act(json!({ "do": "idea", "project": p.id }), Some(Words { text: "Louder music".into(), pictures: vec![] }));
    let has = |m: &Mirror| m.board.cards.iter().find(|c| c.project_id == p.id).cloned();
    let card = has(&until(&link, "card", |m| has(m).is_some())).unwrap();
    assert_eq!((card.title.as_str(), card.status, card.said.as_str()), ("Louder music", Status::Idea, "Louder music"));

    link.open(Some(p.id), Some(card.id));
    link.act(json!({ "do": "move", "card": card.id, "to": "todo" }), None);
    let m = until(&link, "move", |m| has(m).is_some_and(|c| c.status == Status::Todo) && m.board.events.len() >= 2);
    store.add_card(p.id, &NewCard::from_thought("Second"), "test").unwrap();
    let later = until(&link, "second card", |m| m.board.cards.iter().any(|c| c.title == "Second"));
    let ids: Vec<_> = later.board.events.iter().map(|e| e.id).collect();
    assert!(ids.len() >= m.board.events.len() && ids.windows(2).all(|w| w[0] < w[1]), "every event once: {ids:?}");
}

#[test]
fn what_you_wrote_comes_back_if_it_cannot_be_sent() {
    let (_, p) = project("fails");
    let link = Link::start(&paired(), || {}).unwrap();
    let words = Words { text: "keep me".into(), pictures: vec!["C:/not/there.png".into()] };
    link.act(json!({ "do": "tell", "project": p.id }), Some(words));
    let start = Instant::now();
    let failed = loop {
        if let Some(f) = link.failed().pop() {
            break f;
        }
        assert!(start.elapsed() < Duration::from_secs(10));
        std::thread::sleep(Duration::from_millis(20));
    };
    assert_eq!(failed.words.unwrap().text, "keep me");
}

#[test]
fn pictures_are_copied_here() {
    let (store, p) = project("shots");
    fs::create_dir_all(paths::images()).unwrap();
    let shot = paths::images().join("shot.png");
    let bytes = [0x89, b'P', b'N', b'G', b'\r', b'\n', 0x1a, b'\n', 1, 2, 3];
    fs::write(&shot, bytes).unwrap();
    let gone = paths::images().join("gone.png").to_string_lossy().into_owned();
    let new = NewCard { title: "Shots".into(), images: vec![shot.to_string_lossy().into_owned(), gone], ..Default::default() };
    let card = store.add_card(p.id, &new, "test").unwrap();
    let link = Link::start(&paired(), || {}).unwrap();
    link.open(Some(p.id), Some(card.id));
    let images = |m: &Mirror| m.board.cards.iter().find(|c| c.id == card.id).unwrap().images.clone();
    let here = images(&until(&link, "picture", |m| images(m).len() == 1));
    assert!(here[0].contains("far-pictures") && fs::read(&here[0]).unwrap() == bytes);
}

#[test]
fn only_the_pc_you_paired_with_is_trusted() {
    far();
    let mut pc = paired();
    pc.cert = "0".repeat(64);
    let e = Wire::new(&pc).unwrap().get("/board").unwrap_err();
    assert!(e.downcast_ref::<dibs_link::Refused>().is_none(), "nothing was asked: {e}");
}

#[test]
fn a_pc_that_was_forgotten_is_told_so() {
    let (store, _) = project("forgotten");
    let mut pc = paired();
    pc.key = "stale".into();
    let link = Link::start(&pc, || {}).unwrap();
    let start = Instant::now();
    while link.state() != State::Forgotten {
        assert!(start.elapsed() < Duration::from_secs(10), "{:?}", link.state());
        std::thread::sleep(Duration::from_millis(20));
    }
    drop(store);
}
