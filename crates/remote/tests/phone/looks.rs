//! What the phone gets to see.

use std::{fs, process::Command};

use dibs_core::{EventKind, NewCard, paths};
use serde_json::json;

use crate::common::{Phone, paired, project};

#[test]
fn the_log_pairs_steps_with_their_results() {
    let (store, p) = project("log");
    let phone = paired(&store);
    let card = store.add_card(p.id, &NewCard { title: "logged".into(), ..Default::default() }, "test").unwrap().id;
    store.log(card, EventKind::Tool, "worker", "Read: C:/x/Foo.cs", "the file").unwrap();
    store.log(card, EventKind::Error, "worker", "Failed: Read: C:/x/Foo.cs", &"n".repeat(9000)).unwrap();
    store.log(card, EventKind::Say, "worker", "", "Not there.").unwrap();

    let (_, log) = phone.get(&format!("/card/{card}/log"));
    let step = log["lines"].as_array().unwrap().iter().find(|l| l["kind"] == "step").unwrap();
    assert_eq!((&step["title"], &step["text"], &step["failed"]), (&json!("Reading"), &json!("Foo.cs"), &json!(true)));
    assert!(log.to_string().contains("Not there."));
    assert!(!log.to_string().contains("nnnn"), "long output is only sent when asked for");

    let (_, open) = phone.get(&format!("/card/{card}/log/{}", step["id"]));
    assert_eq!(open["went_in"], "the file");
    assert!(open["came_out"].as_str().unwrap().ends_with("There is more than fits here."));
}

#[test]
fn changes_come_from_git() {
    let (store, p) = project("changes");
    let phone = paired(&store);
    let git = |args: &[&str]| {
        let who = ["-c", "user.name=t", "-c", "user.email=t@t", "-c", "init.defaultBranch=main"];
        let out = Command::new("git").current_dir(&p.path).args(who).args(args).output().unwrap();
        assert!(out.status.success(), "{}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    };
    let _ = fs::remove_dir_all(format!("{}/.git", p.path));
    git(&["init", "-q"]);
    let save = |text: &str| {
        fs::write(format!("{}/a.txt", p.path), text).unwrap();
        git(&["add", "."]);
        git(&["commit", "-qm", "x"]);
        git(&["rev-parse", "HEAD"])
    };
    let (base, head) = (save("one\n"), save("two\n"));
    let card = store.add_card(p.id, &NewCard { title: "changed".into(), ready: true, ..Default::default() }, "test").unwrap().id;
    assert_eq!(phone.get(&format!("/card/{card}")).1["has_changes"], false);
    assert!(store.claim(card).unwrap());
    store.to_check(card, "done", Some(&base), Some(&head)).unwrap();
    let (_, changes) = phone.get(&format!("/card/{card}/changes"));
    let lines: Vec<_> = changes["lines"].as_array().unwrap().iter().filter_map(|l| l.as_str()).collect();
    assert!(lines.contains(&"-one") && lines.contains(&"+two"), "{lines:?}");
}

fn fetch(phone: &Phone, path: &str) -> (u16, Vec<u8>) {
    let mut r = phone.http.get(Phone::url(path)).header("Authorization", format!("Bearer {}", phone.key)).call().unwrap();
    (r.status().as_u16(), r.body_mut().read_to_vec().unwrap())
}

#[test]
fn pictures_can_be_seen_and_other_files_cant() {
    let (store, p) = project("seen");
    let phone = paired(&store);
    let file = |name: &str, bytes: &[u8]| {
        let path = format!("{}/{name}", p.path);
        fs::write(&path, bytes).unwrap();
        path
    };
    let png = b"\x89PNG\r\n\x1a\nrest";
    let images = vec![file("shot.png", png), file("passwords.png", b"hunter2")];
    let card = store.add_card(p.id, &NewCard { title: "seen".into(), images: images.clone(), ..Default::default() }, "test").unwrap().id;
    assert_eq!(fetch(&phone, &format!("/card/{card}/picture/0")), (200, png.to_vec()));
    assert_eq!(fetch(&phone, &format!("/card/{card}/picture/1")).0, 400, "it only looks like one");
    assert_eq!(fetch(&phone, &format!("/card/{card}/picture/2")).0, 400);

    store.tell_planner(p.id, "look", &images[..1]).unwrap();
    let line = store.chat(p.id).unwrap()[0].id;
    assert_eq!(fetch(&phone, &format!("/project/{}/line/{line}/picture/0", p.id)).0, 200);
}

#[test]
fn a_newer_phone_app_is_offered_and_sent() {
    let (store, _) = project("app");
    let phone = paired(&store);
    assert_eq!(phone.get("/phone-app").0, 400);
    let before = phone.get("/board").1;
    assert!(before["board"]["app"].is_null());

    fs::create_dir_all(paths::phone_app()).unwrap();
    let app = vec![7u8; 300_000];
    fs::write(paths::phone_app().join("dibs-9.apk"), b"old").unwrap();
    fs::write(paths::phone_app().join("dibs-10.apk"), &app).unwrap();
    let after = phone.get("/board").1;
    assert_eq!(after["board"]["app"], 10);
    assert_ne!(after["rev"], before["rev"], "a waiting phone hears about it");
    assert_eq!(fetch(&phone, "/phone-app"), (200, app));
    assert_eq!(fetch(&Phone::stranger(), "/phone-app").0, 401);
}
