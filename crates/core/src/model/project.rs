use serde::{Deserialize, Serialize};

/// Where workers do their work.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    /// Each card gets its own git worktree and branch.
    Worktree,
    /// Cards work in the project folder itself, one at a time. For Unity,
    /// Blender and anything that is not a git repo.
    Shared,
}

impl Mode {
    pub fn key(self) -> &'static str {
        match self {
            Self::Worktree => "worktree",
            Self::Shared => "shared",
        }
    }

    pub fn parse(s: &str) -> Self {
        if s == "worktree" { Self::Worktree } else { Self::Shared }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Project {
    pub id: i64,
    pub name: String,
    pub path: String,
    pub mode: Mode,
    /// The branch finished cards merge into.
    pub base_branch: String,
    pub max_workers: i64,
    /// Workers only pick up cards while this is on.
    pub running: bool,
    /// Merge a card that passes the checker without asking.
    pub auto_accept: bool,
    /// For the planner, workers and checkers; see `claude::MODELS`.
    pub model: String,
    pub effort: String,
    /// Extra rules every worker and checker gets.
    pub notes: String,
    /// A folder with guides that every Claude on this project is pointed to.
    /// Empty for none.
    pub docs: String,
    /// For a Dreamport: the folder of the game it reads. Empty for anything else.
    pub game: String,
    /// The Claude session behind the planner chat.
    pub planner_session: Option<String>,
    /// Continue that session as a copy, so the original stays as it was.
    pub planner_fork: bool,
}

impl Project {
    /// How many cards may run at once, whatever the setting says.
    pub fn worker_limit(&self) -> i64 {
        match self.mode {
            Mode::Worktree => self.max_workers.clamp(1, 4),
            Mode::Shared => 1,
        }
    }
}
