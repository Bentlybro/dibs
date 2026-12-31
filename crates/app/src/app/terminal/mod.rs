//! A new terminal window for the things that belong in one.

#[cfg(not(windows))]
mod linux;
#[cfg(windows)]
mod windows;

use anyhow::Context;
use dibs_core::{Project, paths};

#[cfg(not(windows))]
use linux as here;
#[cfg(windows)]
use windows as here;

/// Run a `dibs` command in a new terminal window, in the project's folder.
pub fn open(project: &Project, args: &[&str]) -> anyhow::Result<()> {
    here::open(&project.path, &paths::sibling("dibs"), args).context("could not open a terminal")
}
