//! Which `claude` to run.

use std::{
    ffi::OsString,
    path::{Path, PathBuf},
};

use dibs_core::host;

const EXE: &str = if cfg!(windows) { "claude.exe" } else { "claude" };

pub fn program() -> OsString {
    if let Some(set) = std::env::var_os("DIBS_CLAUDE") {
        return set;
    }
    let path = std::env::var_os("PATH").unwrap_or_default();
    find(std::env::split_paths(&path), &host::user_home()).map_or_else(|| "claude".into(), Into::into)
}

/// An app opened from a menu often doesn't get the PATH your terminal has, so
/// also look where Claude installs itself.
fn find(path: impl Iterator<Item = PathBuf>, home: &Path) -> Option<PathBuf> {
    path.flat_map(|dir| [dir.join(EXE), from_npm(&dir)])
        .chain([".local/bin", ".claude/local"].map(|p| home.join(p).join(EXE)))
        .find(|p| p.is_file())
}

/// On Windows npm puts a small script on the PATH, which can't pass on long
/// instructions. The real program sits below it.
fn from_npm(dir: &Path) -> PathBuf {
    dir.join("node_modules/@anthropic-ai/claude-code/bin").join(EXE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_every_kind_of_install() {
        let dir = std::env::temp_dir().join(format!("dibs-program-{}", std::process::id()));
        let (npm, home) = (dir.join("npm"), dir.join("home"));
        let put = |p: &Path| {
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(p, "").unwrap();
        };
        let look = || find([dir.join("empty"), npm.clone()].into_iter(), &home);
        assert_eq!(look(), None);
        let usual = home.join(".local/bin").join(EXE);
        put(&usual);
        assert_eq!(look(), Some(usual));
        put(&from_npm(&npm));
        assert_eq!(look(), Some(from_npm(&npm)), "what is on the PATH comes first");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
