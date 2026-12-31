pub fn run() -> anyhow::Result<()> {
    let (store, project) = super::here()?;
    print!("{}\n\n{}", project.name, dibs_mcp::board_text(&store.cards(project.id)?));
    Ok(())
}
