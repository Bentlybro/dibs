use std::{io, os::windows::process::CommandExt, path::Path, process::Command};

pub fn open(folder: &str, dibs: &Path, args: &[&str]) -> io::Result<()> {
    if Command::new("wt").args(["-w", "new", "-d", folder]).arg(dibs).args(args).spawn().is_ok() {
        return Ok(());
    }
    // No Windows Terminal: use a plain console window.
    const CREATE_NEW_CONSOLE: u32 = 0x10;
    Command::new(dibs).args(args).current_dir(folder).creation_flags(CREATE_NEW_CONSOLE).spawn()?;
    Ok(())
}
