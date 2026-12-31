//! Letters that look at home on your computer, or egui's own without them.

#[cfg_attr(windows, path = "windows.rs")]
#[cfg_attr(not(windows), path = "linux.rs")]
mod system;

use std::{path::PathBuf, sync::Arc};

use egui::{FontData, FontDefinitions, FontFamily};

/// The name of the heavier family used for titles.
pub const BOLD: &str = "bold";

/// Font files on this computer. Any of them may be missing.
struct Found {
    text: Option<PathBuf>,
    bold: Option<PathBuf>,
    code: Option<PathBuf>,
    /// Agents write all sorts of symbols. These step in when the fonts above
    /// don't have one.
    symbols: Vec<PathBuf>,
}

pub fn install(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let bold = FontFamily::Name(BOLD.into());
    let fallback = fonts.families.get(&FontFamily::Proportional).cloned().unwrap_or_default();
    fonts.families.insert(bold.clone(), fallback);
    let found = system::find();
    for (name, file, family) in
        [("text", found.text, FontFamily::Proportional), ("title", found.bold, bold), ("code", found.code, FontFamily::Monospace)]
    {
        if let Some(name) = add(&mut fonts, name.into(), file) {
            fonts.families.entry(family).or_default().insert(0, name);
        }
    }
    for (i, file) in found.symbols.into_iter().enumerate() {
        if let Some(name) = add(&mut fonts, format!("symbols-{i}"), Some(file)) {
            fonts.families.values_mut().for_each(|list| list.push(name.clone()));
        }
    }
    ctx.set_fonts(fonts);
}

fn add(fonts: &mut FontDefinitions, name: String, file: Option<PathBuf>) -> Option<String> {
    let bytes = std::fs::read(file?).ok()?;
    fonts.font_data.insert(name.clone(), Arc::new(FontData::from_owned(bytes)));
    Some(name)
}
