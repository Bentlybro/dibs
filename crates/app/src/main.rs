//! The dibs window.
#![windows_subsystem = "windows"]

mod app;
mod crash;
mod graphics;
mod single;
mod ui;

use dibs_core::{Store, paths};
use dibs_runner::Runner;

fn main() {
    if let Err(e) = start() {
        rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Error)
            .set_title("dibs")
            .set_description(format!("dibs could not start.\n\n{e:#}"))
            .show();
    }
}

fn start() -> anyhow::Result<()> {
    crash::watch();
    // Only one window may hand out cards. The open one notices that it was
    // asked for and comes to the front.
    let store = Store::open_default()?;
    let Some(_lock) = single::claim()? else {
        return if store.window_asked()? { Ok(()) } else { store.ask_window(None) };
    };
    single::tell_installer();
    let runner = Runner::start(paths::db_file())?;
    graphics::open(move |cc| {
        ui::window::no_top_line(cc);
        app::App::new(&cc.egui_ctx, store, runner)
    })
}
