use serde::{Deserialize, Serialize};

/// Who wrote a line in the planner chat.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Speaker {
    You,
    Planner,
    /// dibs itself: what the planner really did on the board.
    Board,
    /// dibs itself, when something went wrong.
    Problem,
}

impl Speaker {
    pub fn key(self) -> &'static str {
        match self {
            Self::You => "you",
            Self::Planner => "planner",
            Self::Board => "board",
            Self::Problem => "problem",
        }
    }

    pub fn parse(s: &str) -> Self {
        [Self::You, Self::Planner, Self::Board].into_iter().find(|v| v.key() == s).unwrap_or(Self::Problem)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ChatLine {
    pub id: i64,
    pub ts: i64,
    pub who: Speaker,
    pub text: String,
    pub images: Vec<String>,
    /// False while your message waits for the planner to be free.
    pub sent: bool,
}
