//! Is everything here that the workers need? Asks the programs themselves.

use dibs_core::process;
use serde_json::Value;

use crate::command;

/// The first Claude Code that knows every option dibs uses.
const OLDEST: [u32; 3] = [2, 1, 267];

#[derive(Clone, Debug, PartialEq)]
pub enum Claude {
    Missing,
    TooOld(String),
    SignedOut,
    Ready(String),
}

#[derive(Clone, Debug, PartialEq)]
pub enum Git {
    Missing,
    /// Git refuses to save work until it knows a name to put on it.
    NoName,
    Ready(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Ready {
    pub claude: Claude,
    pub git: Git,
}

impl Ready {
    /// Takes a second or two, so not from the window's own thread.
    pub fn look() -> Self {
        Self { claude: claude(), git: git() }
    }

    /// Without Claude nothing works. Without git most things do.
    pub fn can_work(&self) -> bool {
        matches!(self.claude, Claude::Ready(_))
    }

    pub fn all_good(&self) -> bool {
        self.can_work() && matches!(self.git, Git::Ready(_))
    }
}

/// What it printed, and whether it was happy.
fn ask(program: impl AsRef<std::ffi::OsStr>, args: &[&str]) -> Option<(String, bool)> {
    let out = process::quiet(program).args(args).stdin(std::process::Stdio::null()).output().ok()?;
    Some((String::from_utf8_lossy(&out.stdout).trim().to_string(), out.status.success()))
}

fn claude() -> Claude {
    let program = command::program();
    let Some((said, _)) = ask(&program, &["--version"]) else { return Claude::Missing };
    let version = said.split_whitespace().next().unwrap_or_default().to_string();
    if too_old(&version) {
        return Claude::TooOld(version);
    }
    match ask(&program, &["auth", "status"]) {
        Some((said, _)) if signed_out(&said) => Claude::SignedOut,
        // An answer we can't read is no reason to stop anyone.
        _ => Claude::Ready(version),
    }
}

fn signed_out(status: &str) -> bool {
    serde_json::from_str::<Value>(status).is_ok_and(|v| v["loggedIn"] == false)
}

fn too_old(version: &str) -> bool {
    let parts: Vec<u32> = version.split('.').map_while(|p| p.parse().ok()).collect();
    parts.len() == 3 && parts.as_slice() < OLDEST.as_slice()
}

fn git() -> Git {
    let Some((said, true)) = ask("git", &["--version"]) else { return Git::Missing };
    let set = |key| ask("git", &["config", "--global", key]).is_some_and(|(v, _)| !v.is_empty());
    if set("user.name") && set("user.email") { Git::Ready(said.replace("git version ", "")) } else { Git::NoName }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_an_old_claude() {
        assert!(too_old("2.1.266") && too_old("2.0.999") && too_old("1.9.0"));
        assert!(!too_old("2.1.267") && !too_old("2.2.0") && !too_old("3.0.0"));
        assert!(!too_old("") && !too_old("nightly"), "not sure is not a no");
    }

    #[test]
    fn only_a_clear_no_means_signed_out() {
        assert!(signed_out(r#"{"loggedIn": false, "authMethod": "none"}"#));
        assert!(!signed_out(r#"{"loggedIn": true}"#) && !signed_out("") && !signed_out("error: unknown command"));
    }
}
