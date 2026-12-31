//! Bold, italics, code and links inside a line.

use egui::{Color32, FontId, TextFormat, text::LayoutJob};

use crate::ui::theme;

/// In a table a new line can only be written as a tag.
fn with_breaks(text: &str) -> String {
    ["<br/>", "<br />", "<BR>"].iter().fold(text.to_string(), |t, tag| t.replace(tag, "<br>")).replace("<br>", "\n")
}

/// Lay out one piece of text, with its marks turned into looks.
pub fn job(text: &str, size: f32, color: Color32, strong: bool) -> LayoutJob {
    let text = &with_breaks(text);
    let mut job = LayoutJob::default();
    let normal = if strong { theme::bold(size) } else { FontId::proportional(size) };
    for (style, words) in pieces(text) {
        let mut look = TextFormat { font_id: normal.clone(), color, ..Default::default() };
        match style {
            Style::Plain => {}
            Style::Bold => look.font_id = theme::bold(size),
            Style::Italic => look.italics = true,
            Style::Code => {
                look.font_id = FontId::monospace(size - 1.0);
                look.color = theme::BLUE;
            }
        }
        job.append(words, 0.0, look);
    }
    job
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Style {
    Plain,
    Bold,
    Italic,
    Code,
}

const MARKS: [(&str, Style); 3] = [("**", Style::Bold), ("`", Style::Code), ("*", Style::Italic)];

/// Split on `**bold**`, `*italic*` and `` `code` ``. A mark with no partner
/// stays as text.
fn pieces(mut line: &str) -> Vec<(Style, &str)> {
    let mut out = Vec::new();
    while !line.is_empty() {
        let found = MARKS.into_iter().filter_map(|(mark, style)| find(line, mark, style)).min_by_key(|f| f.0);
        let Some((start, inside, len, mark, style)) = found else {
            out.push((Style::Plain, line));
            break;
        };
        if start > 0 {
            out.push((Style::Plain, &line[..start]));
        }
        out.push((style, &line[inside..inside + len]));
        line = &line[inside + len + mark..];
    }
    out
}

/// Where the mark starts, where its words start, how long they are.
fn find(line: &str, mark: &str, style: Style) -> Option<(usize, usize, usize, usize, Style)> {
    let start = line.find(mark)?;
    let inside = start + mark.len();
    let len = line[inside..].find(mark).filter(|n| *n > 0)?;
    let words = &line[inside..inside + len];
    // "2 * 3 * 4" is a sum, not italics.
    let sum = style == Style::Italic && (words.starts_with(' ') || words.ends_with(' '));
    (!sum).then_some((start, inside, len, mark.len(), style))
}

#[cfg(test)]
mod tests {
    use super::{Style::*, pieces, with_breaks};

    #[test]
    fn break_tags_are_new_lines() {
        assert_eq!(with_breaks("#4 stop<br>#5 the Q key<br/>#6"), "#4 stop\n#5 the Q key\n#6");
    }

    #[test]
    fn splits_marks() {
        assert_eq!(pieces("a **b** `c` d"), [(Plain, "a "), (Bold, "b"), (Plain, " "), (Code, "c"), (Plain, " d")]);
        assert_eq!(pieces("an *odd* one"), [(Plain, "an "), (Italic, "odd"), (Plain, " one")]);
        assert_eq!(pieces("2 ** 3 and `open"), [(Plain, "2 ** 3 and `open")]);
        assert_eq!(pieces("2 * 3 * 4"), [(Plain, "2 * 3 * 4")]);
        assert_eq!(pieces("caf\u{e9} **\u{e9}**"), [(Plain, "caf\u{e9} "), (Bold, "\u{e9}")]);
        assert!(pieces("").is_empty());
    }
}
