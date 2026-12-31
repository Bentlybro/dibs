use dibs_core::{NewCard, Store};

use super::*;

#[test]
fn everyone_hears_about_the_docs_and_your_words() {
    let dir = std::env::temp_dir().join(format!("dibs-prompts-{}", std::process::id()));
    let docs = dir.join("docs");
    std::fs::create_dir_all(&docs).unwrap();
    std::fs::create_dir_all(dir.join("game")).unwrap();
    std::fs::write(docs.join("README.md"), "start").unwrap();
    std::fs::write(docs.join("vr.md"), "x").unwrap();
    std::fs::write(docs.join("photo.png"), "x").unwrap();
    let store = Store::open(&dir.join("board.db")).unwrap();
    let mut p = store.add_project(&dir.join("game")).unwrap();
    assert!(!planner(&p).contains("## Docs"));
    p.docs = docs.to_string_lossy().into();
    p.notes = "Never push.".into();
    store.save_project(&p).unwrap();
    let p = store.project(p.id).unwrap();

    let new = NewCard { title: "Menu".into(), body: "Make it bigger.".into(), background: "Blue was tried and looked bad.".into(), said: "menu smol".into(), guides: vec!["C:/d/vr.md".into()], ..Default::default() };
    let mut c = store.add_card(p.id, &new, "test").unwrap();
    for text in [planner(&p), session(&p), rules(&p, &c)] {
        assert!(text.contains("README.md first") && text.contains("- vr.md (1 KB)") && text.contains("Never push."));
        assert!(!text.contains("photo.png"));
    }
    for text in [card(&c), check(&c)] {
        assert!(text.contains("Make it bigger.") && text.contains("menu smol") && text.contains("Blue was tried") && text.contains("- C:/d/vr.md"), "{text}");
    }
    c.said = c.body.clone();
    assert!(!card(&c).contains("own words"), "nothing twice");

    std::fs::remove_dir_all(&docs).unwrap();
    assert!(planner(&p).contains("can't be opened"));
    drop(store);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn a_dreamport_gets_its_rules() {
    let dir = std::env::temp_dir().join(format!("dibs-prompts-dp-{}", std::process::id()));
    std::fs::create_dir_all(dir.join("world")).unwrap();
    let store = Store::open(&dir.join("board.db")).unwrap();
    let mut p = store.add_project(&dir.join("world")).unwrap();
    let c = store.add_card(p.id, &NewCard::from_thought("door"), "test").unwrap();
    assert!(!planner(&p).contains("Dreamport") && !rules(&p, &c).contains("Dreamport"));
    p.game = "E:/Games/Alpha".into();
    store.save_project(&p).unwrap();
    let p = store.project(p.id).unwrap();
    for text in [planner(&p), session(&p), rules(&p, &c)] {
        assert!(text.contains("installed at E:/Games/Alpha") && text.contains("over 500 lines") && !text.contains("{game}"));
    }
    assert!(planner(&p).contains("Planning a Dreamport") && !rules(&p, &c).contains("Planning a Dreamport"));
    drop(store);
    let _ = std::fs::remove_dir_all(dir);
}
