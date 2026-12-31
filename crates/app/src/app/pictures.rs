//! Screenshots: pasted, dropped on the window, or picked from a folder.

use std::{path::Path, sync::Arc};

use anyhow::{Context as _, ensure};
use dibs_core::paths;
use egui::{ColorImage, Context, Event};

use super::App;

const KINDS: &[&str] = &["png", "jpg", "jpeg", "gif", "bmp", "webp"];

/// Which box a picture goes with.
#[derive(Clone, Copy, PartialEq)]
pub enum Target {
    Box,
    Reply,
}

impl App {
    /// Pick up pictures that arrived this frame.
    pub(super) fn catch_pictures(&mut self, ctx: &Context) -> anyhow::Result<()> {
        if self.shown().project().is_none() {
            return Ok(());
        }
        let (pasted, dropped) = ctx.input(|i| {
            let pasted: Vec<Arc<ColorImage>> = i
                .events
                .iter()
                .filter_map(|e| if let Event::PasteImage(image) = e { Some(image.clone()) } else { None })
                .collect();
            (pasted, i.raw.dropped_files.clone())
        });
        let target = if self.detail.typing { Target::Reply } else { Target::Box };
        for image in pasted {
            let path = save(&image)?;
            self.attach(target, path);
        }
        for file in dropped {
            let path = keep(file.path())?;
            self.attach(target, path);
        }
        Ok(())
    }

    pub(super) fn pick_pictures(&mut self, target: Target) -> anyhow::Result<()> {
        let files = rfd::FileDialog::new().set_title("Pick pictures").add_filter("Pictures", KINDS).pick_files();
        for file in files.unwrap_or_default() {
            let path = keep(&file)?;
            self.attach(target, path);
        }
        Ok(())
    }

    fn attach(&mut self, target: Target, path: String) {
        match target {
            Target::Box => self.draft.images.push(path),
            Target::Reply => self.detail.reply.images.push(path),
        }
    }
}

fn new_file(kind: &str) -> anyhow::Result<std::path::PathBuf> {
    std::fs::create_dir_all(paths::images())?;
    Ok(paths::images().join(format!("{}.{kind}", uuid::Uuid::new_v4())))
}

fn save(image: &ColorImage) -> anyhow::Result<String> {
    let path = new_file("png")?;
    let [w, h] = image.resolution();
    let bytes: Vec<u8> = image.pixels().iter().flat_map(|p| p.to_srgba_unmultiplied()).collect();
    image::save_buffer(&path, &bytes, w as u32, h as u32, image::ColorType::Rgba8).context("could not save that picture")?;
    Ok(path.to_string_lossy().to_string())
}

/// Copy a file in, so the card still has it if you move the original.
fn keep(file: &Path) -> anyhow::Result<String> {
    let kind = file.extension().unwrap_or_default().to_string_lossy().to_lowercase();
    ensure!(KINDS.contains(&kind.as_str()), "{} isn't a picture dibs can use.", file.display());
    let path = new_file(&kind)?;
    std::fs::copy(file, &path).context("could not copy that picture")?;
    Ok(path.to_string_lossy().to_string())
}

/// Open a picture, or another file, in the program you use for it.
pub fn view(path: &str) -> anyhow::Result<()> {
    let viewer = if cfg!(windows) { "explorer" } else { "xdg-open" };
    let mut child = std::process::Command::new(viewer).arg(path).spawn().context("could not open it")?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_pasted_picture_is_saved_as_it_looked() {
        let dir = std::env::temp_dir().join(format!("dibs-pictures-{}", std::process::id()));
        // SAFETY: no other test in this program uses the environment.
        unsafe { std::env::set_var("DIBS_HOME", &dir) };
        let rgba = [255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 9, 8, 7, 255];
        let path = save(&ColorImage::from_rgba_unmultiplied([2, 2], &rgba)).unwrap();
        let back = image::open(&path).unwrap().to_rgba8();
        assert_eq!((back.dimensions(), back.as_raw().as_slice()), ((2, 2), rgba.as_slice()));

        assert_ne!(keep(Path::new(&path)).unwrap(), path, "a dropped file is copied in");
        assert!(keep(Path::new("notes.txt")).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
