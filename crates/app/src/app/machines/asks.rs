//! Things that aren't on the board, asked for when you open them.

use std::{
    sync::{
        Arc,
        mpsc::{self, Receiver, Sender},
    },
    thread,
};

use dibs_core::Project;
use dibs_link::Wire;
use egui::Context;
use serde_json::Value;

use super::App;
use crate::ui::settings::SettingsDraft;

enum Answer {
    Changes(i64, Vec<String>),
    Settings(Box<SettingsDraft>),
    Problem(String),
}

pub struct Asks {
    tell: Sender<Answer>,
    answers: Receiver<Answer>,
    ctx: Context,
}

impl Asks {
    pub fn new(ctx: &Context) -> Self {
        let (tell, answers) = mpsc::channel();
        Self { tell, answers, ctx: ctx.clone() }
    }

    fn ask(&self, what: impl FnOnce() -> anyhow::Result<Answer> + Send + 'static) {
        let (tell, ctx) = (self.tell.clone(), self.ctx.clone());
        thread::spawn(move || {
            let _ = tell.send(what().unwrap_or_else(|e| Answer::Problem(format!("{e:#}"))));
            ctx.request_repaint();
        });
    }

    pub fn changes(&self, wire: Arc<Wire>, card: i64) {
        self.ask(move || {
            let v: Value = serde_json::from_slice(&wire.get(&format!("/card/{card}/changes"))?)?;
            let mut lines: Vec<String> = serde_json::from_value(v["lines"].clone())?;
            if let Some(cut) = v["cut"].as_u64().filter(|n| *n > 0) {
                lines.push(format!("{cut} more lines"));
            }
            Ok(Answer::Changes(card, lines))
        });
    }

    pub fn settings(&self, wire: Arc<Wire>, project: Project, pause_at: i64) {
        self.ask(move || {
            let v: Value = serde_json::from_slice(&wire.get(&format!("/project/{}/settings", project.id))?)?;
            let can_copy = v["can_copy"].as_bool().unwrap_or(false);
            Ok(Answer::Settings(Box::new(SettingsDraft { project, pause_at, can_copy, more: false })))
        });
    }
}

impl App {
    pub(super) fn answers(&mut self) {
        for (i, m) in self.far.iter_mut().enumerate() {
            while let Ok(answer) = m.asks.answers.try_recv() {
                match answer {
                    Answer::Changes(card, lines) if m.data.open().1 == Some(card) => m.data.diff = Some(lines),
                    Answer::Settings(draft) if self.at == Some(i) => self.settings = Some(*draft),
                    Answer::Problem(why) => self.problem = Some(format!("{}: {why}", m.pc.name)),
                    // You went on to something else.
                    _ => {}
                }
            }
        }
    }
}

/// The part of a settings window that is sent back.
pub fn change(d: &SettingsDraft) -> Value {
    let p = &d.project;
    serde_json::json!({
        "do": "settings", "project": p.id, "auto_accept": p.auto_accept, "mode": p.mode.key(), "workers": p.max_workers,
        "model": p.model, "effort": p.effort, "notes": p.notes, "branch": p.base_branch, "pause_at": d.pause_at,
    })
}
