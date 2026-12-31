use dibs_core::NewCard;

pub fn run(words: &[String]) -> anyhow::Result<()> {
    let (store, project) = super::here()?;
    let card = store.add_card(project.id, &NewCard::from_thought(&words.join(" ")), "you")?;
    println!("Idea #{} saved to {}.", card.id, project.name);
    Ok(())
}
