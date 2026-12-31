//! Writes down why dibs fell over, since a window has nowhere to print it.

use std::{fs::OpenOptions, io::Write, panic};

use dibs_core::{paths, time};

/// An old file this big has told its story.
const FULL: u64 = 200_000;

pub fn watch() {
    let usual = panic::take_hook();
    panic::set_hook(Box::new(move |info| {
        let file = paths::crash_file();
        let full = file.metadata().is_ok_and(|m| m.len() > FULL);
        let mut how = OpenOptions::new();
        if let Ok(mut f) = how.create(true).write(true).append(!full).truncate(full).open(file) {
            let _ = writeln!(f, "{} dibs {}: {info}", time::now(), env!("CARGO_PKG_VERSION"));
        }
        usual(info);
    }));
}
