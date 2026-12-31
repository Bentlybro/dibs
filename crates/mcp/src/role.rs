/// Who is on the other end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// Your own Claude, filing cards for a project.
    Planner { project: i64 },
    /// The planner behind the box in the window. What you wrote to it is on the
    /// board, so quotes can be checked.
    Chat { project: i64 },
    /// Any other Claude session of yours. It can file cards like the planner,
    /// and also do cards itself.
    Session { project: i64 },
    /// Builds one card.
    Worker { card: i64 },
    /// Checks one card.
    Checker { card: i64 },
}

impl Role {
    pub fn who(self) -> &'static str {
        match self {
            Self::Planner { .. } | Self::Chat { .. } => "planner",
            Self::Session { .. } => "session",
            Self::Worker { .. } => "worker",
            Self::Checker { .. } => "checker",
        }
    }
}
