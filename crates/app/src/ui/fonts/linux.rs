//! Every Linux has other fonts in other places; `fc-match` knows them.

use std::{path::PathBuf, process::Command};

use super::Found;

const TEXT: &str = "Inter,Noto Sans,Ubuntu,Cantarell,DejaVu Sans,sans-serif";
const CODE: &str = "JetBrains Mono,Noto Sans Mono,Ubuntu Mono,DejaVu Sans Mono,monospace";

pub fn find() -> Found {
    Found {
        text: best(TEXT, "regular"),
        bold: best(TEXT, "semibold"),
        code: best(CODE, "regular"),
        symbols: ["Noto Sans Symbols 2", "DejaVu Sans"].iter().filter_map(|f| best(f, "regular")).collect(),
    }
}

/// `fc-match` always answers with the nearest thing it has. A collection of
/// several fonts in one file could give us the wrong one, so skip those.
fn best(families: &str, weight: &str) -> Option<PathBuf> {
    let out = Command::new("fc-match").args(["-f", "%{file}", &format!("{families}:{weight}:variable=false")]).output().ok()?;
    let file = PathBuf::from(String::from_utf8(out.stdout).ok()?);
    file.extension().is_some_and(|x| x == "ttf" || x == "otf").then_some(file)
}
