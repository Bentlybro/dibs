pub mod add;
pub mod check;
pub mod list;
pub mod mcp;
pub mod open;
pub mod plan;
pub mod resume;

use dibs_core::{Project, Store};

/// The board, and the project for the folder you are in (added if it is new).
fn here() -> anyhow::Result<(Store, Project)> {
    let store = Store::open_default()?;
    let project = store.add_project(&std::env::current_dir()?)?;
    Ok((store, project))
}
