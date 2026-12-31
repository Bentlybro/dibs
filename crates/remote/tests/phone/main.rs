//! A pretend phone talking to the real link, over the real encryption.

mod acts;
mod common;
mod looks;

use std::time::{Duration, Instant};

use dibs_core::{NewCard, Status};
use serde_json::{Value, json};

use common::{Phone, link, paired, project};

#[test]
fn a_code_lets_in_one_phone_and_forgetting_it_shuts_it_out() {
    let (store, _) = project("pair");
    let mut phone = Phone::stranger();
    assert_eq!(phone.get("/board").0, 401);
    assert_eq!(phone.post("/act", json!({ "key": "x", "do": "idea", "project": 1, "text": "hi" })).0, 401);
    assert_eq!(phone.post("/pair", json!({ "code": "guess", "name": "Bad" })).0, 403);

    let text = link().1.open_pairing();
    let code = text.split("code=").nth(1).unwrap().to_string();
    assert_eq!(phone.post("/pair", json!({ "code": "guess", "name": "Bad" })).0, 403);
    let (status, answer) = phone.post("/pair", json!({ "code": code, "name": "Fold" }));
    assert_eq!(status, 200, "a wrong guess doesn't use up the code");
    phone.key = answer["key"].as_str().unwrap().into();
    assert_eq!(phone.get("/board").0, 200);
    assert_eq!(phone.post("/pair", json!({ "code": code, "name": "Second" })).0, 403);

    let id = store.phones().unwrap().iter().find(|p| p.name == "Fold").unwrap().id;
    store.forget_phone(id).unwrap();
    assert_eq!(phone.get("/board").0, 401);
}

#[test]
fn sending_twice_does_it_once() {
    let (store, p) = project("twice");
    let phone = paired(&store);
    let idea = json!({ "key": "idea-1", "do": "idea", "project": p.id, "text": "louder music" });
    assert_eq!((phone.post("/act", idea.clone()).0, phone.post("/act", idea).0), (200, 200));
    let cards = store.cards(p.id).unwrap();
    assert_eq!(cards.len(), 1);
    assert_eq!((cards[0].title.as_str(), cards[0].status), ("louder music", Status::Idea));
}

#[test]
fn news_arrives_while_waiting() {
    let (store, p) = project("news");
    let phone = paired(&store);
    let rev = phone.get("/board").1["rev"].as_str().unwrap().to_string();
    let add = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(700));
        store.add_card(p.id, &NewCard { title: "fresh news".into(), ..Default::default() }, "test").unwrap();
    });
    let start = Instant::now();
    // Other tests change the board too, so keep asking until ours shows up.
    let mut have = rev;
    loop {
        let (_, look) = phone.get(&format!("/board?wait=20&have={have}"));
        if look.to_string().contains("fresh news") {
            break;
        }
        have = look["rev"].as_str().unwrap().into();
        assert!(start.elapsed() < Duration::from_secs(15));
    }
    assert!(start.elapsed() >= Duration::from_millis(600));
    add.join().unwrap();
}

#[test]
fn pictures_come_along_and_other_files_dont() {
    let (store, p) = project("pictures");
    let phone = paired(&store);
    let auth = format!("Bearer {}", phone.key);
    let send = |bytes: &[u8]| {
        let mut r = phone.http.post(Phone::url("/picture")).header("Authorization", &auth).send(bytes).unwrap();
        (r.status().as_u16(), r.body_mut().read_json::<Value>().unwrap())
    };
    let mut photo = vec![0xff, 0xd8, 0xff, 0xe0];
    photo.resize(5_000_000, 7);
    let (status, answer) = send(&photo);
    assert_eq!(status, 200, "a big photo fits");
    assert_eq!(send(b"MZ not a picture").0, 400);

    let act = |key: &str, name: &str| {
        phone.post("/act", json!({ "key": key, "do": "idea", "project": p.id, "text": "", "pictures": [name] })).0
    };
    assert_eq!(act("p1", answer["name"].as_str().unwrap()), 200);
    assert_eq!(store.cards(p.id).unwrap()[0].images.len(), 1);
    for bad in ["../board.db", "phone-../../board.db", "phone-missing.jpg", "C:\\Windows\\win.ini"] {
        assert_eq!(act(bad, bad), 400, "{bad}");
    }
}

#[test]
fn a_refused_request_says_why() {
    let (store, p) = project("why");
    let phone = paired(&store);
    let card = store.add_card(p.id, &NewCard { title: "not started".into(), ..Default::default() }, "test").unwrap();
    let (status, answer) = phone.post("/act", json!({ "key": "a", "do": "accept", "card": card.id }));
    assert_eq!(status, 400);
    assert!(answer["error"].as_str().unwrap().contains("isn't ready to accept"));
    let (_, look) = phone.get(&format!("/card/{}", card.id));
    assert_eq!((look["title"].as_str(), look["can_accept"].as_bool()), (Some("not started"), Some(false)));
}

#[test]
fn a_forgotten_phone_is_cut_off_while_it_waits() {
    let (store, _) = project("cut");
    let phone = paired(&store);
    let id = store.phones().unwrap().iter().find(|p| p.name == phone.key).unwrap().id;
    let forget = std::thread::spawn(move || {
        std::thread::sleep(Duration::from_millis(600));
        store.forget_phone(id).unwrap();
    });
    let start = Instant::now();
    let mut have = String::new();
    loop {
        let (status, look) = phone.get(&format!("/board?wait=30&have={have}"));
        if status == 401 {
            break;
        }
        have = look["rev"].as_str().unwrap().into();
    }
    assert!(start.elapsed() < Duration::from_secs(5));
    forget.join().unwrap();
}
