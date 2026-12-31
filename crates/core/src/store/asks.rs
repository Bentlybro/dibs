//! Messages to the planner that dibs writes for you when you press a button.

use super::Store;
use crate::Speaker;

/// The first message when a session moves into the chat.
const HELLO_AGAIN: &str = "This session now plans on the dibs board. Look at list_cards. Then tell me in a few lines \
    where we were, and which leftover pieces of work from this chat you would file as cards. Don't file them yet.";

const WHAT_WAS_LEFT: &str = "Tell me in a few lines what was going on and what was left over. File nothing until I say so.";

impl Store {
    /// Have the planner turn a rough idea into a proper card.
    pub fn ask_write_up(&self, card: i64) -> anyhow::Result<()> {
        let card = self.card(card)?;
        let ask = format!("Write up idea #{} \"{}\" as a proper card. Leave it in Ideas.", card.id, card.title);
        self.tell_planner(card.project_id, &ask, &[])
    }

    /// Clear the chat and carry on with a copy of this Claude session.
    pub fn continue_session(&self, project: i64, session: &str) -> anyhow::Result<()> {
        self.restart_chat(project, Some(session))?;
        self.tell_planner(project, HELLO_AGAIN, &[])
    }

    /// Hand over what was said in earlier chats, as `chats::read` gives it.
    pub fn give_chats(&self, project: i64, words: &str) -> anyhow::Result<()> {
        self.tell_planner(project, &format!("{words}\n\n{WHAT_WAS_LEFT}"), &[])
    }

    /// Say in the chat that something you asked for went wrong.
    pub fn planner_problem(&self, project: i64, why: &anyhow::Error) -> anyhow::Result<()> {
        self.planner_line(project, Speaker::Problem, &format!("{why:#}"))
    }
}
