//! dibs on your other PCs, shown in this window.

mod acts;
mod asks;
mod connect;

use dibs_core::Store;
use dibs_link::{Link, Pc, State};
use egui::{Context, UserAttentionType, ViewportCommand};

pub use connect::Connect;

use super::{App, BoardData};
use asks::Asks;

const SAVED: &str = "other_pcs";

pub struct Machine {
    pub pc: Pc,
    pub data: BoardData,
    link: Link,
    asks: Asks,
}

impl Machine {
    fn new(pc: Pc, ctx: &Context) -> anyhow::Result<Self> {
        let window = ctx.clone();
        let link = Link::start(&pc, move || window.request_repaint())?;
        Ok(Self { pc, data: BoardData::far(), link, asks: Asks::new(ctx) })
    }

    pub fn state(&self) -> State {
        self.link.state()
    }

    /// True if what we know about the PC itself changed.
    fn take(&mut self, mirror: dibs_core::snapshot::Mirror, needs_you: &mut bool) -> bool {
        self.data.live = mirror.live.into_iter().collect();
        self.data.planners = mirror.planners.into_iter().collect();
        // It sends all of them, each time.
        self.data.events.clear();
        let first = self.data.projects.is_empty();
        *needs_you |= self.data.take(mirror.board) && !first;
        let before = self.pc.clone();
        self.pc.name = mirror.pc;
        self.pc.learn(&mirror.addresses);
        self.pc != before
    }
}

pub fn saved(store: &Store, ctx: &Context) -> Vec<Machine> {
    let saved = store.setting(SAVED).ok().flatten().and_then(|v| serde_json::from_str::<Vec<Pc>>(&v).ok());
    saved.unwrap_or_default().into_iter().filter_map(|pc| Machine::new(pc, ctx).ok()).collect()
}

impl App {
    pub(super) fn refresh_far(&mut self, ctx: &Context) {
        self.connected(ctx);
        let (mut needs_you, mut learned) = (false, false);
        for m in &mut self.far {
            let (project, card) = m.data.open();
            m.link.open(project, card);
            if let Some(mirror) = m.link.news() {
                learned |= m.take(mirror, &mut needs_you);
            }
            for f in m.link.failed() {
                self.problem = Some(format!("{}: {}", m.pc.name, f.why));
                if let Some(words) = f.words {
                    self.draft.give_back(&words.text, words.pictures);
                }
            }
        }
        self.answers();
        if learned && let Err(e) = self.save_pcs() {
            self.problem = Some(format!("{e:#}"));
        }
        if needs_you && !ctx.input(|i| i.focused) {
            ctx.send_viewport_cmd(ViewportCommand::RequestUserAttention(UserAttentionType::Informational));
        }
    }

    pub(super) fn look(&mut self, at: Option<usize>) {
        if self.at != at {
            self.at = at.filter(|i| *i < self.far.len());
            self.detail.reset();
            self.settings = None;
        }
    }

    pub(super) fn forget_pc(&mut self, at: usize) -> anyhow::Result<()> {
        self.look(None);
        if at < self.far.len() {
            self.far.remove(at);
        }
        self.save_pcs()
    }

    fn save_pcs(&self) -> anyhow::Result<()> {
        let pcs: Vec<&Pc> = self.far.iter().map(|m| &m.pc).collect();
        self.store.set_setting(SAVED, &serde_json::to_string(&pcs)?)
    }
}

#[cfg(test)]
mod tests {
    use dibs_core::{NewCard, Store, snapshot::Snapshot};

    use super::*;

    #[test]
    fn a_far_board_keeps_your_place_and_calls_you_once() {
        let home = std::env::temp_dir().join(format!("dibs-far-{}", std::process::id()));
        let store = Store::open(&home.join("board.db")).unwrap();
        let mut ids = Vec::new();
        for name in ["one", "two"] {
            std::fs::create_dir_all(home.join(name)).unwrap();
            ids.push(store.add_project(&home.join(name)).unwrap().id);
        }
        let mut data = BoardData::far();
        let look = |data: &mut BoardData| {
            let (project, card) = data.open();
            data.take(Snapshot::read(&store, dibs_core::snapshot::Open { project, card, after: 0 }).unwrap())
        };
        assert!(!look(&mut data) && data.overview && data.projects.len() == 2);

        data.go(ids[1]);
        let card = store.add_card(ids[1], &NewCard::from_thought("Louder"), "test").unwrap();
        look(&mut data);
        assert_eq!((data.open().0, data.cards.len()), (Some(ids[1]), 1));
        data.select(Some(card.id));
        data.mark(card.id, false);

        store.move_unstarted(card.id, dibs_core::Status::Todo, "test").unwrap();
        assert!(store.claim(card.id).unwrap());
        store.to_you(card.id, dibs_core::NeedsReason::Question, "Which song?").unwrap();
        assert!(look(&mut data), "it needs you now");
        assert!(!look(&mut data), "said once");
        assert_eq!(data.open(), (Some(ids[1]), Some(card.id)));

        store.hide_project(ids[1]).unwrap();
        look(&mut data);
        assert_eq!(data.open().0, Some(ids[0]), "on to one that is still there");
        drop(store);
        let _ = std::fs::remove_dir_all(home);
    }
}
