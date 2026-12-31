//! Opens the window with the graphics card, or without one.
//!
//! A server or a virtual machine often has no graphics driver. Windows can
//! draw in software there, so a failed first try gets a second one.
use std::{cell::RefCell, rc::Rc};

use eframe::{CreationContext, NativeOptions, Renderer};

use crate::{app::App, ui};

type Make = Box<dyn FnOnce(&CreationContext<'_>) -> App>;

pub fn open(make: impl FnOnce(&CreationContext<'_>) -> App + 'static) -> anyhow::Result<()> {
    let make: Rc<RefCell<Option<Make>>> = Rc::new(RefCell::new(Some(Box::new(make))));
    let first = run(Renderer::Glow, &make);
    // Once the app was made, the error is about something else.
    if cfg!(windows) && first.is_err() && make.borrow().is_some() {
        return software(&make);
    }
    first
}

#[cfg(windows)]
fn software(make: &Rc<RefCell<Option<Make>>>) -> anyhow::Result<()> {
    run(Renderer::Wgpu, make)
}

#[cfg(not(windows))]
fn software(_: &Rc<RefCell<Option<Make>>>) -> anyhow::Result<()> {
    anyhow::bail!("no graphics driver")
}

fn run(renderer: Renderer, make: &Rc<RefCell<Option<Make>>>) -> anyhow::Result<()> {
    let options = NativeOptions { viewport: ui::icon::viewport(), renderer, ..Default::default() };
    let make = make.clone();
    eframe::run_native("dibs", options, Box::new(move |cc| {
        let make = make.borrow_mut().take().ok_or("the window was already made")?;
        Ok(Box::new(make(cc)))
    }))
    .map_err(|e| anyhow::anyhow!("{e}"))
}
