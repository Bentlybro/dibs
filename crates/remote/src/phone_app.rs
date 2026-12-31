//! The phone app, handed out by the PC so it can update without a store.
//! `scripts/phone-app` puts each version here as `dibs-<number>.apk`. Android
//! itself refuses one that wasn't signed with the same key.

use std::path::PathBuf;

use dibs_core::paths;

pub fn newest() -> Option<(u32, PathBuf)> {
    let files = std::fs::read_dir(paths::phone_app()).ok()?;
    files.flatten().filter_map(|f| Some((version(f.file_name().to_str()?)?, f.path()))).max()
}

fn version(name: &str) -> Option<u32> {
    name.strip_prefix("dibs-")?.strip_suffix(".apk")?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::version;

    #[test]
    fn only_finished_files_count() {
        assert_eq!(version("dibs-12.apk"), Some(12));
        for other in ["dibs-12.apk.part", "dibs-.apk", "dibs.apk", "notes.txt"] {
            assert_eq!(version(other), None, "{other}");
        }
    }
}
