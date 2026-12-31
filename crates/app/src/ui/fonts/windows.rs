use std::path::Path;

use super::Found;

pub fn find() -> Found {
    let windows = std::env::var("WINDIR").unwrap_or_else(|_| r"C:\Windows".into());
    let file = |name: &str| Path::new(&windows).join("Fonts").join(name);
    Found {
        text: Some(file("segoeui.ttf")),
        bold: Some(file("seguisb.ttf")),
        code: Some(file("consola.ttf")),
        symbols: vec![file("seguisym.ttf"), file("seguiemj.ttf")],
    }
}
