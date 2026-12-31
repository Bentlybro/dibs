//! What the buttons do while another PC's board is on screen.

use anyhow::bail;
use dibs_core::Status;
use dibs_link::Words;
use egui::Context;
use serde_json::json;

use super::{App, asks};
use crate::{app::Action, ui::{draft::Draft, dreamport::Ask}};

impl App {
    /// What only changes your own look at the board. Gives back anything else.
    fn browse(&mut self, at: usize, action: Action) -> Option<Action> {
        let Some(m) = self.far.get_mut(at) else {
            self.at = None;
            return None;
        };
        let data = &mut m.data;
        match action {
            Action::Aim(id) => data.point(id),
            Action::OpenProject(id) => data.go(id),
            Action::OpenCard(project, card) => {
                data.go(project);
                data.select(Some(card));
                self.detail.reset();
            }
            Action::ShowAll => {
                data.select(None);
                data.overview = true;
            }
            Action::Select(id) => {
                data.select(id);
                self.detail.reset();
            }
            Action::ShowChat(on) => {
                // An open card is in the chat's place.
                let hidden = data.selected_card().is_some();
                data.select(None);
                self.chat_open = on || hidden;
            }
            Action::Fold(column) => data.flip(column.key()),
            Action::Mark { card, range } => data.mark(card, range),
            Action::ClearMarks => data.marked.clear(),
            other => return Some(other),
        }
        None
    }

    pub(crate) fn run_far(&mut self, ctx: &Context, at: usize, action: Action) -> anyhow::Result<()> {
        let Some(action) = self.browse(at, action) else { return Ok(()) };
        let Some(m) = self.far.get_mut(at) else { return Ok(()) };
        let project = m.data.project().map(|p| p.id);
        let act = match action {
            Action::LoadDiff => {
                if let Some(c) = m.data.selected_card() {
                    // Empty until it comes, so it is asked for once.
                    let id = c.id;
                    m.data.diff = Some(Vec::new());
                    m.asks.changes(m.link.asker(), id);
                }
                return Ok(());
            }
            Action::OpenSettings => {
                if let Some(p) = m.data.project() {
                    m.asks.settings(m.link.asker(), p.clone(), m.data.pause_at);
                }
                return Ok(());
            }

            // Words you wrote.
            Action::Send | Action::SaveIdea if project.is_some() => {
                let send = matches!(action, Action::Send);
                let words = words(&mut self.draft);
                if send {
                    self.chat_open = true;
                    m.data.select(None);
                    m.data.overview = false;
                }
                m.link.act(json!({ "do": if send { "tell" } else { "idea" }, "project": project }), Some(words));
                return Ok(());
            }
            Action::Reply(card) => {
                m.link.act(json!({ "do": "reply", "card": card }), Some(words(&mut self.detail.reply)));
                return Ok(());
            }
            Action::CarryOn(card) => json!({ "do": "reply", "card": card, "text": "Carry on where you left off." }),
            Action::Answer(question, text) => json!({ "do": "answer", "question": question, "text": text }),

            // Buttons.
            Action::SkipQuestion { id, project } => json!({ "do": "skip", "question": id, "project": project }),
            Action::SetRunning(project, on) => json!({ "do": "running", "project": project, "on": on }),
            Action::StopPlanner => json!({ "do": "stop_planner", "project": project }),
            Action::NewChat => json!({ "do": "new_chat", "project": project }),
            Action::Move(card, to) => json!({ "do": "move", "card": card, "to": to.key() }),
            Action::MoveMarked(to) => {
                let cards: Vec<i64> = m.data.marked.drain().collect();
                if to == Status::Archived && m.data.open().1.is_some_and(|c| cards.contains(&c)) {
                    m.data.select(None);
                }
                json!({ "do": "move_together", "cards": cards, "to": to.key() })
            }
            Action::ArchiveDone(card) => json!({ "do": "archive", "card": card }),
            Action::Accept(card) => json!({ "do": "accept", "card": card }),
            Action::Stop(card) => json!({ "do": "stop", "card": card }),
            Action::GiveBack(card) => json!({ "do": "give_back", "card": card }),
            Action::WriteUp(card) => {
                m.data.select(None);
                self.chat_open = true;
                json!({ "do": "write_up", "card": card })
            }
            Action::RemoveProject(id) => {
                self.settings = None;
                m.data.overview = true;
                json!({ "do": "remove_project", "project": id })
            }
            Action::CloseSettings => match self.settings.take() {
                Some(d) => asks::change(&d),
                None => return Ok(()),
            },

            // These need that PC's own files.
            Action::PickDocs | Action::PickGame | Action::OpenSessions | Action::PlannerInTerminal => {
                bail!("That one has to be done on {} itself.", m.pc.name)
            }

            // The rest is about this PC.
            Action::AddProject | Action::Dreamport(Ask::Open) => {
                self.look(None);
                return self.run(ctx, action);
            }
            other => return self.run(ctx, other),
        };
        m.link.act(act, None);
        Ok(())
    }
}

/// Take what is in a box. If it can't be sent, it comes back.
fn words(draft: &mut Draft) -> Words {
    let d = std::mem::take(draft);
    Words { text: d.text, pictures: d.images }
}
