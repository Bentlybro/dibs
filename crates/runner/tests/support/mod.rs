// Each test file uses only part of this.
#![allow(dead_code)]

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::OnceLock,
    thread::sleep,
    time::{Duration, Instant},
};

use dibs_core::{Card, ChatLine, NewCard, Project, Store, paths};
use dibs_runner::Runner;

/// One board and one runner for the whole test run, as in the real app.
fn runner() -> &'static Runner {
    static RUNNER: OnceLock<Runner> = OnceLock::new();
    RUNNER.get_or_init(|| {
        let home = root().join("home");
        let fake = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .with_file_name("debug")
            .join(format!("examples/fake-claude{}", std::env::consts::EXE_SUFFIX));
        assert!(fake.exists(), "{} is missing", fake.display());
        // SAFETY: runs once, before any other thread of ours reads the environment.
        unsafe {
            std::env::set_var("DIBS_HOME", &home);
            std::env::set_var("DIBS_CLAUDE", fake);
        }
        Runner::start(paths::db_file()).unwrap()
    })
}

fn root() -> &'static Path {
    static ROOT: OnceLock<PathBuf> = OnceLock::new();
    ROOT.get_or_init(|| {
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("board");
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    })
}

pub fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git").current_dir(dir).args(args).output().unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

pub struct Bench {
    pub store: Store,
    pub dir: PathBuf,
    pub project: Project,
}

impl Bench {
    /// A small git project with workers switched on.
    pub fn new(name: &str) -> Self {
        let dir = root().join(name);
        fs::create_dir_all(&dir).unwrap();
        git(&dir, &["init", "-q"]);
        git(&dir, &["symbolic-ref", "HEAD", "refs/heads/main"]);
        git(&dir, &["config", "user.name", "Test"]);
        git(&dir, &["config", "user.email", "test@example.com"]);
        git(&dir, &["config", "core.autocrlf", "false"]);
        fs::write(dir.join("readme.txt"), "hello\n").unwrap();
        git(&dir, &["add", "-A"]);
        git(&dir, &["commit", "-qm", "start"]);
        Self::open(dir)
    }

    pub fn plain(name: &str) -> Self {
        let dir = root().join(name);
        fs::create_dir_all(&dir).unwrap();
        Self::open(dir)
    }

    fn open(dir: PathBuf) -> Self {
        runner();
        let store = Store::open(&paths::db_file()).unwrap();
        let mut project = store.add_project(&dir).unwrap();
        project.max_workers = 2;
        if dir.ends_with("plain") {
            // It sits inside this repo, but it is not a project of its own.
            assert_eq!(project.mode, dibs_core::Mode::Shared);
        }
        store.save_project(&project).unwrap();
        store.set_running(project.id, true).unwrap();
        Self { store, dir, project }
    }

    pub fn runner(&self) -> &'static Runner {
        runner()
    }

    pub fn accept(&self, id: i64) {
        runner().accept(id);
    }

    pub fn card(&self, body: &str) -> i64 {
        self.add(body, vec![])
    }

    pub fn card_after(&self, body: &str, needs: i64) -> i64 {
        self.add(body, vec![needs])
    }

    fn add(&self, body: &str, depends_on: Vec<i64>) -> i64 {
        let new = NewCard { title: body.into(), body: body.into(), ready: true, depends_on, ..Default::default() };
        self.store.add_card(self.project.id, &new, "test").unwrap().id
    }

    pub fn card_now(&self, id: i64) -> Card {
        self.store.card(id).unwrap()
    }

    pub fn prompts(&self, id: i64) -> Vec<String> {
        self.store.events(id, 0).unwrap().into_iter().filter(|e| e.who == "fake").map(|e| e.body).collect()
    }

    pub fn until(&self, id: i64, ok: impl Fn(&Card) -> bool) -> Card {
        self.wait(id, || Some(self.card_now(id)).filter(|c| ok(c)))
    }

    pub fn until_event(&self, id: i64, title: &str) {
        self.wait(id, || self.store.events(id, 0).unwrap().iter().any(|e| e.title == title).then_some(()))
    }

    /// What the chat says, once `ok` is happy with it.
    pub fn chat_until(&self, ok: impl Fn(&[ChatLine]) -> bool) -> Vec<ChatLine> {
        let start = Instant::now();
        loop {
            let lines = self.store.chat(self.project.id).unwrap();
            if ok(&lines) {
                return lines;
            }
            assert!(start.elapsed() < Duration::from_secs(40), "waited too long: {lines:#?}");
            sleep(Duration::from_millis(50));
        }
    }

    fn wait<T>(&self, id: i64, mut ready: impl FnMut() -> Option<T>) -> T {
        let start = Instant::now();
        loop {
            if let Some(t) = ready() {
                return t;
            }
            if start.elapsed() > Duration::from_secs(40) {
                let story: Vec<_> = self.store.events(id, 0).unwrap().into_iter().map(|e| (e.title, e.body)).collect();
                panic!("waited too long: {:#?}\n{story:#?}", self.card_now(id));
            }
            sleep(Duration::from_millis(50));
        }
    }
}
