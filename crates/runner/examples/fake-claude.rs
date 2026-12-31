//! Stands in for `claude` in the tests. The card's body tells it what to do.

use std::{fs, path::Path, process::Command, thread, time::Duration};

use dibs_core::{EventKind, Report, Store, paths};

fn git(args: &[&str]) {
    assert!(Command::new("git").args(args).output().unwrap().status.success(), "git {args:?}");
}

fn main() {
    let prompt = std::io::read_to_string(std::io::stdin()).unwrap();
    let args: Vec<String> = std::env::args().collect();
    let resumed = args.iter().any(|a| a == "--resume");
    let after = |f: &str| args.iter().position(|a| a == f).map(|i| args[i + 1].clone());
    let session = after("--session-id").or(after("--resume")).unwrap();
    if session.starts_with("gone") {
        eprintln!("No conversation found");
        std::process::exit(1);
    }
    let forked = args.iter().any(|a| a == "--fork-session");
    let session = if forked { format!("copy-of-{session}") } else { session };
    let role = std::env::var("DIBS_ROLE").unwrap();
    let asks = role == "worker" && std::fs::read_to_string("ask-first.txt").is_ok();
    let mode = if asks { "default" } else { "auto" };
    println!(r#"{{"type":"system","subtype":"init","session_id":"{session}","permissionMode":"{mode}"}}"#);

    if role == "planner" {
        if prompt.contains("SLEEP") {
            thread::sleep(Duration::from_secs(60));
        }
        let text = format!("heard: {prompt}");
        let line = serde_json::json!({ "type": "assistant", "message": { "content": [{ "type": "text", "text": text }] } });
        return println!("{line}");
    }

    let store = Store::open(&paths::db_file()).unwrap();
    let id: i64 = std::env::var("DIBS_CARD").unwrap().parse().unwrap();
    let card = store.card(id).unwrap();
    let does = |w: &str| card.body.contains(w);
    store.log(id, EventKind::Note, "fake", "prompt", &prompt).unwrap();

    if role == "checker" {
        let fail = does("BAD_ALWAYS") || (does("BAD_ONCE") && card.bounces == 0);
        store.report(id, &if fail { Report::Failed("wrong".into()) } else { Report::Passed("fine".into()) }).unwrap();
        return;
    }
    if does("SILENT") {
        return;
    }
    if does("SLEEP") && !resumed {
        thread::sleep(Duration::from_secs(60));
    }
    if does("ASK") && !resumed {
        return store.report(id, &Report::Question("which?".into())).unwrap();
    }
    if prompt.contains("merging clashes") {
        let _ = Command::new("git").args(["merge", "main"]).output().unwrap();
        fs::write("same.txt", "both\n").unwrap();
        git(&["add", "-A"]);
        git(&["commit", "-qm", "resolve"]);
    } else if does("WRITE") {
        let file = card.body.split("WRITE ").nth(1).unwrap().split_whitespace().next().unwrap();
        fs::write(Path::new(file), format!("card {id} {}\n", card.bounces)).unwrap();
        if !(does("FORGET") && card.nudges == 0) {
            git(&["add", "-A"]);
            git(&["commit", "-qm", "work", "--allow-empty"]);
        }
    }
    if does("LINGER") {
        // A dev server left running, holding our output pipe open.
        let mut server = if cfg!(windows) { Command::new("ping") } else { Command::new("setsid") };
        server.args(if cfg!(windows) { ["-n", "60", "127.0.0.1"].as_slice() } else { &["sleep", "60"] });
        #[allow(clippy::zombie_processes, reason = "leaving it behind is the point")]
        server.spawn().unwrap();
    }
    store.report(id, &Report::Finished("did it".into())).unwrap();
}
