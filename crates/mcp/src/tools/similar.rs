//! Spots an idea that is probably on the board already. Workers can't see each
//! other, so two of them often notice the same thing.

use std::collections::HashSet;

use dibs_core::{Card, Status};

/// Words that say nothing about what a card is about.
const FILLER: &[&str] = &["a", "an", "the", "to", "from", "in", "on", "of", "for", "and", "or", "with", "add", "make", "line"];

fn words(title: &str) -> HashSet<String> {
    title
        .to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty() && !FILLER.contains(w))
        .map(str::to_string)
        .collect()
}

/// An open card that shares most of its title with this one.
pub fn find<'a>(title: &str, cards: &'a [Card]) -> Option<&'a Card> {
    let new = words(title);
    cards.iter().filter(|c| c.status != Status::Done).find(|c| {
        let old = words(&c.title);
        let shared = new.intersection(&old).count();
        shared >= 2 && shared * 4 >= new.len().min(old.len()) * 3
    })
}
