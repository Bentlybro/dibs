//! The computer dibs runs on, and the person's own folder there.

use std::path::PathBuf;

/// Your user folder.
pub fn user_home() -> PathBuf {
    let windows = if cfg!(windows) { std::env::var_os("USERPROFILE") } else { None };
    windows.or_else(|| std::env::var_os("HOME")).unwrap_or_default().into()
}

/// Where programs keep their data for you.
pub fn data_home() -> PathBuf {
    let (var, usual) = if cfg!(windows) { ("LOCALAPPDATA", "AppData/Local") } else { ("XDG_DATA_HOME", ".local/share") };
    // The XDG rules say to ignore a path that isn't absolute.
    let set = std::env::var_os(var).map(PathBuf::from).filter(|p| p.is_absolute());
    set.unwrap_or_else(|| user_home().join(usual))
}

/// What this computer calls itself.
pub fn name() -> String {
    let name = if cfg!(windows) {
        std::env::var("COMPUTERNAME").ok()
    } else {
        std::fs::read_to_string("/proc/sys/kernel/hostname").ok()
    };
    name.map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).unwrap_or_else(|| "Your PC".into())
}
