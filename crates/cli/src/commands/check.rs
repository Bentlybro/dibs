use anyhow::ensure;
use dibs_core::paths;
use dibs_runner::ready::{Claude, Git, Ready};

/// Is everything here that dibs needs? Fails when workers can't work.
pub fn run() -> anyhow::Result<()> {
    let ready = Ready::look();
    println!("dibs {}", env!("CARGO_PKG_VERSION"));
    let window = paths::sibling("dibs-app");
    println!("Window: {}", if window.is_file() { "ready" } else { "MISSING. dibs-app has to sit next to dibs; install again" });
    match &ready.claude {
        Claude::Ready(v) => println!("Claude Code: ready, version {v}"),
        Claude::Missing => println!("Claude Code: MISSING. Install it from https://code.claude.com/docs/en/setup"),
        Claude::TooOld(v) => println!("Claude Code: TOO OLD, version {v}. Run: claude update"),
        Claude::SignedOut => println!("Claude Code: SIGNED OUT. The person signs in with: claude auth login"),
    }
    match &ready.git {
        Git::Ready(v) => println!("Git: ready, version {v}"),
        Git::Missing => println!("Git: missing. dibs works without, but nothing can be undone and one worker builds at a time"),
        Git::NoName => println!("Git: needs a name. Run: git config --global user.name \"...\" and git config --global user.email \"...\""),
    }
    ensure!(ready.can_work() && window.is_file(), "\nNot ready yet. See above.");
    println!("\nReady.");
    Ok(())
}
