//! Your own words for a card. The planner points at them; the text itself
//! comes from what you wrote, so it can't change on the way.

use anyhow::ensure;
use dibs_core::{Speaker, Store};

#[derive(Clone, Copy, PartialEq)]
pub enum Quotes {
    /// Look them up in the chat.
    Checked,
    /// The chat happened in a terminal, which the board can't see.
    AsGiven,
}

pub fn words(store: &Store, project: i64, quotes: Option<Vec<String>>, how: Quotes) -> anyhow::Result<String> {
    // A chat keeps the tools as they were when it began, so one from before
    // an update may not know this field.
    ensure!(
        quotes.is_some() || matches!(how, Quotes::AsGiven),
        "Nothing was added: 'said' is missing. If your add_cards and edit_card have no 'said' and 'guides' fields, they are out of date. \
Load them again with ToolSearch (select:mcp__dibs__add_cards,mcp__dibs__edit_card), then use those fields instead of the body."
    );
    let quotes = quotes.unwrap_or_default();
    let quotes: Vec<&str> = quotes.iter().map(|q| q.trim()).filter(|q| !q.is_empty()).collect();
    if let Quotes::AsGiven = how {
        return Ok(quotes.join("\n\n"));
    }
    let chat = store.chat(project)?;
    let yours: Vec<&str> = chat.iter().rev().filter(|l| l.who == Speaker::You && l.sent).map(|l| l.text.as_str()).collect();
    let found: Option<Vec<&str>> = quotes.iter().map(|q| yours.iter().find_map(|text| find(text, q))).collect();
    match found {
        Some(f) if !f.is_empty() => Ok(f.join("\n\n")),
        // Not your exact words, so keep all of what you wrote.
        _ => Ok(store.being_answered(project)?.into_iter().map(|l| l.text).collect::<Vec<_>>().join("\n\n")),
    }
}

/// Where `quote` is in `text`, whatever the capitals, spaces and punctuation.
fn find<'a>(text: &'a str, quote: &str) -> Option<&'a str> {
    let (here, wanted) = (split(text), split(quote));
    if wanted.is_empty() {
        return None;
    }
    let at = here.windows(wanted.len()).position(|w| w.iter().zip(&wanted).all(|(a, b)| a.2 == b.2))?;
    let start = here[at].0;
    // Up to the next space, so a full stop or question mark comes along.
    let end = here[at + wanted.len() - 1].1;
    let end = end + text[end..].find(char::is_whitespace).unwrap_or(text.len() - end);
    Some(&text[start..end])
}

/// Every word with where it starts and ends.
fn split(text: &str) -> Vec<(usize, usize, String)> {
    let mut words = Vec::new();
    let mut start = None;
    for (i, c) in text.char_indices().chain([(text.len(), ' ')]) {
        match (start, c.is_alphanumeric()) {
            (None, true) => start = Some(i),
            (Some(s), false) => {
                words.push((s, i, text[s..i].to_lowercase()));
                start = None;
            }
            _ => {}
        }
    }
    words
}

#[cfg(test)]
mod tests {
    use super::find;

    #[test]
    fn quotes_come_back_as_you_wrote_them() {
        let text = "ok so, the menu is SHIT\n  make it bigger!! and caf\u{e9} blue";
        assert_eq!(find(text, "The menu is shit. Make it bigger"), Some("the menu is SHIT\n  make it bigger!!"));
        assert_eq!(find(text, "caf\u{e9} blue"), Some("caf\u{e9} blue"));
        assert_eq!(find(text, "make it smaller"), None);
        assert_eq!(find(text, "..."), None);
    }
}
