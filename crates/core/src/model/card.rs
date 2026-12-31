use serde::{Deserialize, Serialize};

/// The column a card sits in.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Status {
    Idea,
    Todo,
    Doing,
    NeedsYou,
    Done,
    Archived,
}

impl Status {
    /// The columns shown on the board, left to right.
    pub const COLUMNS: [Status; 5] = [Self::Idea, Self::Todo, Self::Doing, Self::NeedsYou, Self::Done];

    pub fn key(self) -> &'static str {
        match self {
            Self::Idea => "idea",
            Self::Todo => "todo",
            Self::Doing => "doing",
            Self::NeedsYou => "needs_you",
            Self::Done => "done",
            Self::Archived => "archived",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Idea => "Ideas",
            Self::Todo => "Todo",
            Self::Doing => "Doing",
            Self::NeedsYou => "Needs you",
            Self::Done => "Done",
            Self::Archived => "Archived",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [Self::Idea, Self::Todo, Self::Doing, Self::NeedsYou, Self::Done, Self::Archived]
            .into_iter()
            .find(|v| v.key() == s)
    }
}

/// What a card in Doing is waiting on: the builder or the checker.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    Work,
    Check,
}

impl Phase {
    pub fn key(self) -> &'static str {
        match self {
            Self::Work => "work",
            Self::Check => "check",
        }
    }

    pub fn parse(s: &str) -> Self {
        if s == "check" { Self::Check } else { Self::Work }
    }
}

/// Why a card landed in Needs you.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum NeedsReason {
    Review,
    Question,
    Stuck,
    Stopped,
}

impl NeedsReason {
    pub fn key(self) -> &'static str {
        match self {
            Self::Review => "review",
            Self::Question => "question",
            Self::Stuck => "stuck",
            Self::Stopped => "stopped",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Review => "Ready to accept",
            Self::Question => "Has a question",
            Self::Stuck => "Stuck",
            Self::Stopped => "Stopped",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        [Self::Review, Self::Question, Self::Stuck, Self::Stopped].into_iter().find(|v| v.key() == s)
    }
}

/// What the agent told the board through its tools during the current run.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Report {
    Finished(String),
    Question(String),
    Passed(String),
    Failed(String),
}

impl Report {
    pub fn parts(&self) -> (&'static str, &str) {
        match self {
            Self::Finished(t) => ("finished", t),
            Self::Question(t) => ("question", t),
            Self::Passed(t) => ("passed", t),
            Self::Failed(t) => ("failed", t),
        }
    }

    pub fn from_parts(kind: &str, text: String) -> Option<Self> {
        Some(match kind {
            "finished" => Self::Finished(text),
            "question" => Self::Question(text),
            "passed" => Self::Passed(text),
            "failed" => Self::Failed(text),
            _ => return None,
        })
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Card {
    pub id: i64,
    pub project_id: i64,
    pub title: String,
    /// The job, written out clearly for a worker.
    pub body: String,
    /// What a worker should know from before: where things stand, what was
    /// decided, what did not work, what to keep off.
    pub background: String,
    /// Your own words that it came from, untouched.
    pub said: String,
    /// Docs to read before starting, as full paths.
    pub guides: Vec<String>,
    pub done_when: String,
    /// 1 = first, 3 = last.
    pub priority: i64,
    pub status: Status,
    pub phase: Phase,
    pub reason: Option<NeedsReason>,
    /// One-of-a-kind tools this card needs, such as "unity" or "blender".
    pub uses: Vec<String>,
    pub depends_on: Vec<i64>,
    /// Files with screenshots and the like.
    pub images: Vec<String>,
    /// One of your own Claude sessions is on it, so workers keep off.
    pub held: bool,
    /// Worked on in the project folder even if the project uses worktrees.
    pub in_place: bool,
    /// For you to try yourself. No worker takes it and no card waits for it.
    #[serde(default)]
    pub try_out: bool,
    /// Why accepting it did not work, until it does.
    pub merge_problem: String,
    pub session_id: Option<String>,
    /// Message for the worker when its session is next resumed.
    pub next_prompt: Option<String>,
    pub report: Option<Report>,
    /// The builder's own summary, or its question.
    pub summary: String,
    pub check_notes: String,
    pub branch: Option<String>,
    pub worktree: Option<String>,
    pub base_commit: Option<String>,
    pub head_commit: Option<String>,
    pub lines_added: i64,
    pub lines_removed: i64,
    pub nudges: i64,
    pub bounces: i64,
    /// Do not start again before this time (unix seconds).
    pub retry_at: i64,
    pub created: i64,
    pub updated: i64,
}

impl Card {
    /// Your own words, unless the card says nothing else anyway.
    pub fn own_words(&self) -> Option<&str> {
        let said = self.said.trim();
        (!said.is_empty() && said != self.body.trim() && said != self.title.trim()).then_some(said)
    }

    /// Still just as you typed it: nobody has written it up for a worker.
    pub fn is_rough(&self) -> bool {
        let as_typed = self.body.is_empty() || self.body == self.said;
        as_typed && self.done_when.is_empty()
    }

    /// Checked and waiting for you, turned down by the checker but yours to
    /// overrule, or something for you to try.
    pub fn can_accept(&self) -> bool {
        let checked = self.phase == Phase::Check && matches!(self.reason, Some(NeedsReason::Review | NeedsReason::Stuck));
        self.status == Status::NeedsYou && (self.try_out || checked)
    }

    /// What it wants from you while it is in Needs you.
    pub fn call(&self) -> &'static str {
        if self.try_out { "Try it out" } else { self.reason.map_or("", NeedsReason::label) }
    }
}

#[derive(Clone, Debug, Default)]
pub struct NewCard {
    pub title: String,
    pub body: String,
    pub background: String,
    pub said: String,
    pub guides: Vec<String>,
    pub done_when: String,
    pub priority: Option<i64>,
    pub uses: Vec<String>,
    pub depends_on: Vec<i64>,
    pub images: Vec<String>,
    pub try_out: bool,
    pub ready: bool,
}

impl NewCard {
    /// An idea as you typed it. Long ones keep every word in the body and get
    /// a short title from their first line.
    pub fn from_thought(text: &str) -> Self {
        const TITLE: usize = 80;
        let text = text.trim();
        let first = text.lines().next().unwrap_or_default().trim_end();
        if first.chars().count() <= TITLE {
            let body = if first.len() == text.len() { "" } else { text };
            return Self { title: first.into(), body: body.into(), said: text.into(), ..Default::default() };
        }
        let start: String = first.chars().take(TITLE).collect();
        let cut = start.rfind(' ').unwrap_or(start.len());
        Self { title: format!("{}...", start[..cut].trim_end()), body: text.into(), said: text.into(), ..Default::default() }
    }
}

/// Fields to change; `None` leaves a field alone.
#[derive(Clone, Debug, Default)]
pub struct CardEdit {
    pub title: Option<String>,
    pub body: Option<String>,
    pub background: Option<String>,
    pub done_when: Option<String>,
    pub priority: Option<i64>,
    pub uses: Option<Vec<String>>,
    pub depends_on: Option<Vec<i64>>,
    pub images: Option<Vec<String>>,
    pub guides: Option<Vec<String>>,
    pub try_out: Option<bool>,
}

#[cfg(test)]
mod tests {
    use super::NewCard;

    #[test]
    fn thoughts_keep_every_word() {
        let short = NewCard::from_thought(" fix the menu ");
        assert_eq!((short.title.as_str(), short.body.as_str()), ("fix the menu", ""));

        let lines = NewCard::from_thought("Menu ideas\n- bigger\n- blue");
        assert_eq!((lines.title.as_str(), lines.body.as_str()), ("Menu ideas", "Menu ideas\n- bigger\n- blue"));

        let long = "caf\u{e9} word ".repeat(40);
        let card = NewCard::from_thought(&long);
        assert!(card.title.chars().count() <= 83 && card.title.ends_with("..."));
        assert_eq!(card.body, long.trim());
    }
}
