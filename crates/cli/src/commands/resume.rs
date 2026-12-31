use anyhow::{Context, ensure};

pub fn run(extra: &[String]) -> anyhow::Result<()> {
    let (_, project) = super::here()?;
    let status = dibs_runner::command::session(&project, extra).status().context("could not start claude")?;
    ensure!(status.success(), "claude ended with {status}");
    Ok(())
}
