use egui_kittest::{Harness, kittest::Queryable};

use super::*;

struct State {
    d: DreamportDraft,
    started: usize,
    fonts: bool,
}

fn window<'a>(d: DreamportDraft) -> Harness<'a, State> {
    let mut h = Harness::builder().with_size(egui::vec2(900.0, 850.0)).build_ui_state(
        |ui, s: &mut State| {
            if !std::mem::replace(&mut s.fonts, true) {
                crate::ui::fonts::install(ui.ctx());
                return ui.ctx().request_repaint();
            }
            let mut actions = Vec::new();
            show(ui.ctx(), &mut s.d, &mut actions);
            s.started += actions.iter().filter(|a| matches!(a, Action::Dreamport(Ask::Start))).count();
        },
        State { d, started: 0, fonts: false },
    );
    h.run();
    h
}

fn press(h: &mut Harness<State>, label: &str) {
    h.get_by_label(label).click();
    h.run();
}

/// A folder of worlds with one Unity project and one other folder.
fn worlds(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("dibs-worlds-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for d in ["PortalInSomnium/Assets", "PortalInSomnium/ProjectSettings", "Notes"] {
        std::fs::create_dir_all(dir.join(d)).unwrap();
    }
    dir
}

fn draft(worlds: &Path) -> DreamportDraft {
    let game = |n: &str| Game { name: n.into(), path: format!("E:/Games/{n}").into() };
    let games = (0..40).map(|i| game(&format!("Filler {i}"))).chain([game("Portal"), game("Portal 2")]).collect();
    DreamportDraft::new(games, Some(worlds.into()), Some("C:/Docs".into()))
}

#[test]
fn pick_a_game_and_go() {
    let dir = worlds("new");
    let mut h = window(draft(&dir));
    h.get_by_label("Search your games").focus();
    h.run();
    h.get_by_label("Search your games").type_text("portal 2");
    h.run();
    assert!(h.query_by_label("Filler 1").is_none());
    press(&mut h, "Portal 2");
    assert_eq!(h.state().d.folder, Some(dir.join("Portal2InSomnium")));
    press(&mut h, "Plan this Dreamport");
    assert_eq!(h.state().started, 1);
    // Your own docs are an extra. The game isn't.
    h.state_mut().d.docs = None;
    h.run();
    press(&mut h, "Plan this Dreamport");
    assert_eq!(h.state().started, 2);
    h.state_mut().d.game = None;
    h.run();
    press(&mut h, "Plan this Dreamport");
    assert_eq!(h.state().started, 2);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn bring_in_a_project_with_its_session() {
    let dir = worlds("old");
    let mut h = window(draft(&dir));
    press(&mut h, "Bring in one I have");
    assert!(h.query_by_label("Notes").is_none(), "only Unity projects");
    press(&mut h, "PortalInSomnium");
    let d = &mut h.state_mut().d;
    assert_eq!((d.game.clone(), d.name.as_str()), (Some("E:/Games/Portal".into()), "PortalInSomnium"));
    assert_eq!(d.folder, Some(dir.join("PortalInSomnium")));
    d.sessions = vec![SavedSession { id: "abc".into(), title: "Fix the lifts".into(), last_used: 0 }];
    d.session = Some("abc".into());
    h.run();
    // Another game doesn't move the project.
    press(&mut h, "Pick another");
    h.state_mut().d.search = "portal 2".into();
    h.run();
    press(&mut h, "Portal 2");
    press(&mut h, "Bring it in");
    let s = &h.state();
    let start = s.d.ready().unwrap();
    assert_eq!((s.started, start.session.as_deref(), start.folder), (1, Some("abc"), dir.join("PortalInSomnium")));
    assert_eq!(start.game, PathBuf::from("E:/Games/Portal 2"));
    let _ = std::fs::remove_dir_all(dir);
}
