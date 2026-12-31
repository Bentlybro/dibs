use std::path::{Path, PathBuf};

use crate::host;

/// `DIBS_HOME` if set (tests use it), else `%LOCALAPPDATA%\dibs`, or
/// `~/.local/share/dibs` on Linux.
pub fn home() -> PathBuf {
    if let Some(p) = std::env::var_os("DIBS_HOME") {
        return p.into();
    }
    host::data_home().join("dibs")
}

/// Make a folder that only you can look into. On Windows your user folder
/// already sees to that.
pub fn make_private(dir: &Path) -> std::io::Result<()> {
    let mut make = std::fs::DirBuilder::new();
    make.recursive(true);
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut make, 0o700);
    make.create(dir)
}

pub fn db_file() -> PathBuf {
    home().join("board.db")
}

/// Screenshots you paste.
pub fn images() -> PathBuf {
    home().join("images")
}

/// Earlier chats, written out for the planner to read.
pub fn chats() -> PathBuf {
    home().join("chats")
}

/// Versions of the phone app that phones can update to.
pub fn phone_app() -> PathBuf {
    home().join("phone-app")
}

/// What went wrong when dibs itself fell over.
pub fn crash_file() -> PathBuf {
    home().join("crash.txt")
}

/// Problem reports you made, to send to whoever can fix it.
pub fn reports() -> PathBuf {
    home().join("reports")
}

pub fn lock_file() -> PathBuf {
    home().join("app.lock")
}

/// Worktrees live next to the project: `myapp` -> `myapp.dibs/card-12`.
pub fn worktree(project: &Path, card: i64) -> PathBuf {
    let mut name = project.file_name().unwrap_or_default().to_os_string();
    name.push(".dibs");
    project.with_file_name(name).join(format!("card-{card}"))
}

/// A sibling program of the one running now, such as `dibs.exe`.
pub fn sibling(name: &str) -> PathBuf {
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join(&file))).unwrap_or_else(|| file.into())
}

/// Absolute path in plain form, without the `\\?\` prefix Windows adds. A
/// network drive keeps its letter, because Claude knows the folder by that.
pub fn normalize(p: &Path) -> PathBuf {
    let full = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let s = full.to_string_lossy();
    match (s.strip_prefix(r"\\?\UNC\"), s.strip_prefix(r"\\?\")) {
        (Some(share), _) => {
            std::path::absolute(p).ok().filter(|a| has_letter(a)).unwrap_or_else(|| PathBuf::from(format!(r"\\{share}")))
        }
        (_, Some(rest)) => PathBuf::from(rest),
        _ => full,
    }
}

fn has_letter(p: &Path) -> bool {
    p.to_string_lossy().as_bytes().get(1) == Some(&b':')
}
