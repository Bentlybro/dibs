use std::path::Path;

use anyhow::{Context, bail};

/// Run git and return its trimmed output, or its error text.
pub fn git(dir: &Path, args: &[&str]) -> anyhow::Result<String> {
    let out = crate::process::quiet("git")
        .current_dir(dir)
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_EDITOR", "true")
        .args(args)
        .output()
        .context("could not start git")?;
    let text = String::from_utf8_lossy(&out.stdout).trim_end().to_string();
    if out.status.success() {
        return Ok(text);
    }
    let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
    bail!("git {} failed: {}", args.first().unwrap_or(&""), if err.is_empty() { text } else { err })
}
