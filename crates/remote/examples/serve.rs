//! The phone link without the window, to try the phone app against a test
//! board: `DIBS_HOME=... DIBS_LISTEN=127.0.0.1:8761 cargo run -p dibs-remote --example serve`
//! It prints what a phone would scan, and stops when its input closes.

use std::io::Read;

use dibs_core::paths;
use dibs_remote::Remote;
use dibs_runner::Runner;

fn main() -> anyhow::Result<()> {
    anyhow::ensure!(std::env::var_os("DIBS_HOME").is_some(), "Set DIBS_HOME, so this can't touch your own board.");
    let runner = Runner::start(paths::db_file())?;
    let remote = Remote::start(paths::db_file(), runner.handle())?;
    println!("{}", remote.open_pairing());
    std::io::stdin().read_to_end(&mut Vec::new())?;
    Ok(())
}
