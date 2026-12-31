//! Splits Markdown into blocks: paragraphs, lists, tables, code.

#[derive(Debug, PartialEq)]
pub enum Block {
    Heading(String),
    /// Lines that belong together. Their line breaks stay.
    Text(String),
    /// `mark` is a bullet or a number.
    Item { depth: usize, mark: String, text: String },
    Code(String),
    /// The first row is the header.
    Table(Vec<Vec<String>>),
    Quote(String),
    Rule,
    Gap,
}

pub fn parse(text: &str) -> Vec<Block> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while let Some(line) = lines.get(i) {
        let inner = line.trim_start();
        let depth = (line.len() - inner.len()) / 2;
        i += 1;
        if let Some(fence) = fence(inner) {
            let end = lines[i..].iter().position(|l| l.trim() == fence).map_or(lines.len(), |n| i + n);
            out.push(Block::Code(lines[i..end].join("\n")));
            i = end + 1;
        } else if is_row(inner) && lines.get(i).is_some_and(|l| is_divider(l)) {
            let end = lines[i..].iter().position(|l| !is_row(l.trim_start())).map_or(lines.len(), |n| i + n);
            let body = lines[i + 1..end].iter().map(|l| cells(l));
            out.push(Block::Table(std::iter::once(cells(inner)).chain(body).collect()));
            i = end;
        } else if inner.is_empty() {
            if !matches!(out.last(), None | Some(Block::Gap)) {
                out.push(Block::Gap);
            }
        } else if let Some(words) = heading(inner) {
            out.push(Block::Heading(words.into()));
        } else if matches!(inner.trim_end(), "---" | "***" | "___") {
            out.push(Block::Rule);
        } else if let Some((mark, text)) = item(inner) {
            out.push(Block::Item { depth, mark, text: text.into() });
        } else if let Some(said) = inner.strip_prefix('>') {
            match out.last_mut() {
                Some(Block::Quote(q)) => *q += &format!("\n{}", said.trim_start()),
                _ => out.push(Block::Quote(said.trim_start().into())),
            }
        } else {
            match out.last_mut() {
                Some(Block::Text(t)) => *t += &format!("\n{line}"),
                // Indented under a bullet: it goes on.
                Some(Block::Item { text, .. }) if depth > 0 => *text += &format!("\n{inner}"),
                _ => out.push(Block::Text((*line).into())),
            }
        }
    }
    out
}

fn fence(line: &str) -> Option<&'static str> {
    ["```", "~~~"].into_iter().find(|f| line.starts_with(f))
}

fn heading(line: &str) -> Option<&str> {
    let words = line.trim_start_matches('#');
    (words.len() < line.len() && words.starts_with(' ')).then(|| words.trim())
}

fn item(line: &str) -> Option<(String, &str)> {
    for mark in ["- ", "* ", "+ "] {
        if let Some(rest) = line.strip_prefix(mark) {
            return Some(("\u{2022}".into(), rest));
        }
    }
    let digits = line.bytes().take_while(u8::is_ascii_digit).count();
    let rest = line[digits..].strip_prefix(". ").or_else(|| line[digits..].strip_prefix(") "))?;
    (1..=3).contains(&digits).then(|| (format!("{}.", &line[..digits]), rest))
}

fn is_row(line: &str) -> bool {
    line.starts_with('|') && line.trim_end().len() > 1
}

/// The `|---|:--:|` line under a table's header.
fn is_divider(line: &str) -> bool {
    let line = line.trim();
    is_row(line) && line.contains('-') && line.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

fn cells(row: &str) -> Vec<String> {
    let row = row.trim().trim_start_matches('|');
    let row = row.strip_suffix('|').unwrap_or(row);
    // `\|` is a real bar inside a cell.
    row.replace("\\|", "\u{1}").split('|').map(|c| c.trim().replace('\u{1}', "|")).collect()
}

#[cfg(test)]
mod tests {
    use super::{Block::*, *};

    #[test]
    fn finds_every_kind() {
        let text = "# Plan\nfirst\nsecond\n\n1. one\n   more\n  - deep\n```rs\nlet a = 1;\n\nb\n```\n| Cards | What |\n|---|:-:|\n| #1 | a \\| b |\nafter\n> said\n---";
        let row = |a: &str, b: &str| vec![a.to_string(), b.to_string()];
        assert_eq!(
            parse(text),
            [
                Heading("Plan".into()),
                Text("first\nsecond".into()),
                Gap,
                Item { depth: 0, mark: "1.".into(), text: "one\nmore".into() },
                Item { depth: 1, mark: "\u{2022}".into(), text: "deep".into() },
                Code("let a = 1;\n\nb".into()),
                Table(vec![row("Cards", "What"), row("#1", "a | b")]),
                Text("after".into()),
                Quote("said".into()),
                Rule,
            ]
        );
    }

    /// Agents get cut off halfway, and write things that only look like Markdown.
    #[test]
    fn broken_markdown_stays_readable() {
        assert_eq!(parse("```\nopen"), [Code("open".into())]);
        assert_eq!(parse("| not a table |"), [Text("| not a table |".into())]);
        assert_eq!(parse("2026. was"), [Text("2026. was".into())]);
        assert_eq!(parse("#40 is a card"), [Text("#40 is a card".into())]);
        assert!(parse("").is_empty());
    }
}
