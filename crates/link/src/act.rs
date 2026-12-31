//! Sends what you press or write.

use std::{fs, thread};

use anyhow::Context;
use serde_json::{Value, json};

use crate::{Failed, Line, wire::{Refused, Wire}};

/// What you wrote, with pictures as files on this PC.
#[derive(Clone, Default)]
pub struct Words {
    pub text: String,
    pub pictures: Vec<String>,
}

pub(crate) fn send(line: Line, mut act: Value, words: Option<Words>) {
    // Sending something twice does it once.
    act["key"] = json!(uuid::Uuid::new_v4().to_string());
    thread::spawn(move || {
        let sent = with_pictures(&line.wire, act, words.as_ref()).and_then(|act| {
            line.wire.post("/act", &act).or_else(|e| if e.is::<Refused>() { Err(e) } else { line.wire.post("/act", &act) })
        });
        if let Err(e) = sent {
            line.shared().failed.push(Failed { why: format!("{e:#}"), words });
            (line.wake)();
        }
    });
}

fn with_pictures(wire: &Wire, mut act: Value, words: Option<&Words>) -> anyhow::Result<Value> {
    let Some(words) = words else { return Ok(act) };
    act["text"] = json!(words.text);
    let mut names = Vec::new();
    for file in &words.pictures {
        let bytes = fs::read(file).with_context(|| format!("{file} can't be read."))?;
        names.push(wire.send("/picture", &bytes)?["name"].clone());
    }
    act["pictures"] = json!(names);
    Ok(act)
}
