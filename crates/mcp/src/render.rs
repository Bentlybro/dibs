//! Cards as plain text for the model to read.

use dibs_core::{Card, Event, EventKind, Phase, Question, Status};

pub fn line(c: &Card) -> String {
    let mut s = format!("#{} [P{}] {}", c.id, c.priority, c.title);
    if !c.depends_on.is_empty() {
        s += &format!(" (after {})", c.depends_on.iter().map(|d| format!("#{d}")).collect::<Vec<_>>().join(", "));
    }
    if c.try_out {
        s += " - for the person to try";
    } else if let (Status::NeedsYou, Some(r)) = (c.status, c.reason) {
        s += &format!(" - {}", r.label());
    }
    if c.status == Status::Doing {
        s += match (c.held, c.phase) {
            (true, _) => " - taken by the person's own Claude session",
            (false, Phase::Check) => " - handed in, waiting for its checker",
            (false, Phase::Work) => " - with a worker",
        };
    }
    s
}

pub fn board(cards: &[Card]) -> String {
    let mut out = String::new();
    for col in Status::COLUMNS {
        let here: Vec<_> = cards.iter().filter(|c| c.status == col).collect();
        out += &format!("{} ({})\n", col.label(), here.len());
        // Done grows forever; the newest few are enough for context.
        let skip = if col == Status::Done { here.len().saturating_sub(15) } else { 0 };
        for c in &here[skip..] {
            out += &format!("  {}\n", line(c));
        }
    }
    out
}

/// Those the person has not answered yet.
pub fn questions(open: &[Question]) -> String {
    if open.is_empty() {
        return String::new();
    }
    let rows: Vec<_> = open.iter().map(|q| format!("  question {}: {}\n", q.id, q.text)).collect();
    format!("Waiting for the person's answer\n{}", rows.concat())
}

pub fn full(c: &Card, events: &[Event]) -> String {
    let mut out = format!("{}\nColumn: {}\n", line(c), c.status.label());
    let mut part = |name: &str, text: &str| {
        if !text.is_empty() {
            out += &format!("\n{name}:\n{text}\n");
        }
    };
    part("What to do", &c.body);
    part("Background", &c.background);
    part("The person's own words", c.own_words().unwrap_or_default());
    part("Docs to read first", &c.guides.join("\n"));
    part("Done when", &c.done_when);
    part("Uses", &c.uses.join(", "));
    part("Pictures (look at each one with Read)", &c.images.join("\n"));
    part("Summary", &c.summary);
    part("Checker", &c.check_notes);
    part("Branch", c.branch.as_deref().unwrap_or_default());
    let story: Vec<_> = events
        .iter()
        .filter(|e| matches!(e.kind, EventKind::Board | EventKind::Note | EventKind::You))
        .map(|e| if e.body.is_empty() { format!("- {}: {}", e.who, e.title) } else { format!("- {}: {}: {}", e.who, e.title, e.body) })
        .collect();
    let skip = story.len().saturating_sub(30);
    part("Story", &story[skip..].join("\n"));
    out
}
