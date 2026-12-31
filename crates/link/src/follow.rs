//! The thread that keeps the copy fresh.

use std::{
    thread,
    time::{Duration, Instant},
};

use dibs_core::{
    Event,
    snapshot::{Mirror, Open},
};

use crate::{Line, State, pictures, wire::Refused};

/// How long the other PC may hold its answer back while nothing changes. After
/// you open something else, an old question lingers for at most this long.
const WAIT: u64 = 20;
const PAUSES: [u64; 4] = [2, 5, 15, 30];

pub fn start(line: &Line) {
    let line = line.clone();
    let (turn, open) = {
        let s = line.shared();
        (s.turn, s.open)
    };
    thread::spawn(move || Follower { line, turn, open, events: Vec::new(), have: String::new() }.run());
}

struct Follower {
    line: Line,
    turn: u64,
    open: Open,
    /// All events of the open card so far. Only new ones are sent.
    events: Vec<Event>,
    have: String,
}

impl Follower {
    fn run(mut self) {
        let mut failures = 0;
        while self.is_current() {
            match self.look() {
                Ok(mirror) => {
                    failures = 0;
                    self.take(mirror);
                }
                Err(e) if e.downcast_ref::<Refused>().is_some_and(|r| r.code == 401) => {
                    return self.say(State::Forgotten);
                }
                Err(e) => {
                    self.say(State::Offline(format!("{e:#}")));
                    self.pause(PAUSES[failures.min(PAUSES.len() - 1)]);
                    failures += 1;
                }
            }
        }
    }

    fn is_current(&self) -> bool {
        self.line.shared().turn == self.turn
    }

    fn look(&self) -> anyhow::Result<Mirror> {
        // The first answer comes at once.
        let wait = if self.have.is_empty() { 0 } else { WAIT };
        let mut path = format!("/mirror?have={}&wait={wait}&after={}", self.have, self.open.after);
        for (name, id) in [("project", self.open.project), ("card", self.open.card)] {
            if let Some(id) = id {
                path += &format!("&{name}={id}");
            }
        }
        Ok(serde_json::from_slice(&self.line.wire.get(&path)?)?)
    }

    fn take(&mut self, mut mirror: Mirror) {
        self.say(State::Online);
        if mirror.rev == self.have {
            return;
        }
        self.have = mirror.rev.clone();
        self.events.append(&mut mirror.board.events);
        self.open.after = self.events.last().map_or(0, |e| e.id);
        mirror.board.events = self.events.clone();
        // Show the words now, and the pictures once they are here.
        let missing = pictures::use_ours(&mut mirror, self.open);
        if missing.is_empty() {
            return self.publish(mirror);
        }
        let with_gaps = pictures::without(mirror.clone(), &missing);
        self.publish(with_gaps);
        let gone: Vec<_> = missing.into_iter().filter(|p| self.is_current() && !p.fetch(&self.line.wire)).collect();
        self.publish(pictures::without(mirror, &gone));
    }

    fn publish(&self, mirror: Mirror) {
        let mut s = self.line.shared();
        if s.turn == self.turn {
            s.news = Some(mirror);
            drop(s);
            (self.line.wake)();
        }
    }

    fn say(&self, state: State) {
        let mut s = self.line.shared();
        if s.turn == self.turn && s.state != state {
            s.state = state;
            drop(s);
            (self.line.wake)();
        }
    }

    fn pause(&self, seconds: u64) {
        let until = Instant::now() + Duration::from_secs(seconds);
        while Instant::now() < until && self.is_current() {
            thread::sleep(Duration::from_millis(200));
        }
    }
}
