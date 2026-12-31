use serde::{Deserialize, Serialize};

/// One line in a card's story.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum EventKind {
    /// Something the board did: started, moved, merged.
    Board,
    /// Text the agent wrote.
    Say,
    /// A tool the agent used.
    Tool,
    /// A tool that failed, or a run that broke.
    Error,
    /// A progress note, question, result or verdict sent by an agent.
    Note,
    /// Something you wrote.
    You,
}

impl EventKind {
    pub fn key(self) -> &'static str {
        match self {
            Self::Board => "board",
            Self::Say => "say",
            Self::Tool => "tool",
            Self::Error => "error",
            Self::Note => "note",
            Self::You => "you",
        }
    }

    pub fn parse(s: &str) -> Self {
        [Self::Say, Self::Tool, Self::Error, Self::Note, Self::You]
            .into_iter()
            .find(|k| k.key() == s)
            .unwrap_or(Self::Board)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Event {
    pub id: i64,
    pub card_id: i64,
    pub ts: i64,
    pub kind: EventKind,
    /// Who it came from: "worker", "checker", "planner", "board" or "you".
    pub who: String,
    pub title: String,
    pub body: String,
}

impl Event {
    /// Worth showing to someone who only wants the gist.
    pub fn is_highlight(&self) -> bool {
        match self.kind {
            EventKind::Board | EventKind::Note | EventKind::You => true,
            EventKind::Error => self.who == "board" || self.title == "The run failed",
            EventKind::Say | EventKind::Tool => false,
        }
    }
}
