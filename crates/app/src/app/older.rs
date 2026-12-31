//! Gives earlier chats to the planner. They are read beside the window, since
//! a long one takes a while.

use std::sync::mpsc::{Receiver, TryRecvError, channel};

use dibs_core::{chats::{self, Chat}, dreamport::Start};
use egui::Context;

use super::App;

/// What to do once they are read.
pub(super) enum Then {
    TellPlanner(i64),
    Dreamport(Box<Start>),
}

pub(super) struct Reading {
    pub count: usize,
    then: Then,
    done: Receiver<anyhow::Result<String>>,
}

impl App {
    pub(super) fn read_chats(&mut self, ctx: &Context, list: Vec<Chat>, then: Then) {
        let (tell, done) = channel();
        self.reading = Some(Reading { count: list.len(), then, done });
        let ctx = ctx.clone();
        std::thread::spawn(move || {
            // Nobody listens any more after Cancel.
            let _ = tell.send(chats::read(&list));
            ctx.request_repaint();
        });
    }

    pub(super) fn chats_read(&mut self) -> anyhow::Result<()> {
        let Some(r) = &self.reading else { return Ok(()) };
        let words = match r.done.try_recv() {
            Err(TryRecvError::Empty) => return Ok(()),
            Err(TryRecvError::Disconnected) => Err(anyhow::anyhow!("Reading the older chats stopped halfway.")),
            Ok(words) => words,
        };
        let Some(r) = self.reading.take() else { return Ok(()) };
        let words = words?;
        match r.then {
            Then::TellPlanner(project) => {
                self.store.give_chats(project, &words)?;
                self.sessions = None;
                self.chat_open = true;
                self.data.open_project(&self.store, project)?;
                self.runner.wake();
            }
            Then::Dreamport(mut start) => {
                start.extra = [start.extra.trim(), &words].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join("\n\n");
                self.begin_dreamport(&start)?;
            }
        }
        Ok(())
    }
}
