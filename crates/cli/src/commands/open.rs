use anyhow::Context;
use dibs_core::{Store, paths, sessions};

/// Open the window on this folder, which becomes a project if it isn't one.
/// From your user folder and the like, it only opens the window.
pub fn run() -> anyhow::Result<()> {
    if sessions::could_be_project(&std::env::current_dir()?) {
        return this_folder();
    }
    Store::open_default()?.ask_window(None)?;
    launch()
}

/// The same, whatever folder this is.
pub fn this_folder() -> anyhow::Result<()> {
    let (store, project) = super::here()?;
    store.ask_window(Some(project.id))?;
    launch()
}

fn launch() -> anyhow::Result<()> {
    std::process::Command::new(paths::sibling("dibs-app")).spawn().context("could not open the dibs window")?;
    Ok(())
}
