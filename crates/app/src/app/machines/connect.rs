//! Connecting to another PC with the code from its Phone window.

use std::{
    sync::mpsc::{self, Receiver},
    thread,
};

use dibs_core::host;
use dibs_link::{Invite, Pc, Wire};
use egui::Context;

use super::{App, Machine};

#[derive(Default)]
pub struct Connect {
    pub code: String,
    /// Why it didn't work.
    pub problem: Option<String>,
    trying: Option<Receiver<anyhow::Result<Pc>>>,
}

impl Connect {
    pub fn is_trying(&self) -> bool {
        self.trying.is_some()
    }
}

impl App {
    pub(crate) fn connect_pc(&mut self, ctx: &Context) {
        let Some(c) = &mut self.connect else { return };
        let Some(invite) = Invite::parse(&c.code) else {
            c.problem = Some("That isn't a code from dibs. Copy it again on the other PC.".into());
            return;
        };
        let (tell, trying) = mpsc::channel();
        c.problem = None;
        c.trying = Some(trying);
        let ctx = ctx.clone();
        thread::spawn(move || {
            let _ = tell.send(Wire::pair(&invite, &host::name()));
            ctx.request_repaint();
        });
    }

    /// Take up the PC that just answered.
    pub(super) fn connected(&mut self, ctx: &Context) {
        let Some(c) = &mut self.connect else { return };
        let Some(answer) = c.trying.as_ref().and_then(|t| t.try_recv().ok()) else { return };
        c.trying = None;
        let added = answer.and_then(|mut pc| {
            pc.name = "Other PC".into();
            // Connecting to the same one again replaces it.
            self.far.retain(|m| m.pc.cert != pc.cert);
            self.far.push(Machine::new(pc, ctx)?);
            self.save_pcs()
        });
        match added {
            Ok(()) => {
                self.connect = None;
                self.look(self.far.len().checked_sub(1));
            }
            Err(e) => {
                if let Some(c) = &mut self.connect {
                    c.problem = Some(format!("{e:#}"));
                }
            }
        }
    }
}
