//! One question and one answer per connection, over the pinned encryption.
//!
//! It speaks HTTP/1.0: the answer simply ends where the connection does.

use std::{
    fmt,
    io::{Read, Write},
    time::Duration,
};

use anyhow::{Context, bail, ensure};
use flate2::read::GzDecoder;
use serde_json::{Value, json};

use crate::{
    pc::{Invite, Pc},
    pin,
    reach::Reach,
};

/// Longer than the other side ever holds an answer back.
const ANSWER: Duration = Duration::from_secs(70);
const BIGGEST: u64 = 256 * 1024 * 1024;

/// The other PC said no, and why.
#[derive(Debug)]
pub struct Refused {
    pub code: u16,
    pub why: String,
}

impl fmt::Display for Refused {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.why)
    }
}

impl std::error::Error for Refused {}

pub struct Wire {
    reach: Reach,
    key: String,
}

impl Wire {
    pub fn new(pc: &Pc) -> anyhow::Result<Self> {
        Ok(Self { reach: Reach::new(pc.addresses.clone(), pc.port, pin::config(&pc.cert)?), key: pc.key.clone() })
    }

    /// Use up the code, and get a key of our own for it.
    pub fn pair(invite: &Invite, our_name: &str) -> anyhow::Result<Pc> {
        let Invite { addresses, port, cert, code } = invite.clone();
        let mut pc = Pc { name: String::new(), addresses, port, cert, key: String::new() };
        let answer = Self::new(&pc)?.post("/pair", &json!({ "code": code, "name": our_name }))?;
        pc.key = answer["key"].as_str().context("dibs on that PC gave no key.")?.into();
        Ok(pc)
    }

    pub fn learn(&self, addresses: Vec<String>) {
        self.reach.learn(addresses);
    }

    pub fn get(&self, path: &str) -> anyhow::Result<Vec<u8>> {
        self.ask("GET", path, "", &[])
    }

    pub fn post(&self, path: &str, body: &Value) -> anyhow::Result<Value> {
        Ok(serde_json::from_slice(&self.ask("POST", path, "application/json", &serde_json::to_vec(body)?)?)?)
    }

    pub fn send(&self, path: &str, bytes: &[u8]) -> anyhow::Result<Value> {
        Ok(serde_json::from_slice(&self.ask("POST", path, "application/octet-stream", bytes)?)?)
    }

    fn ask(&self, method: &str, path: &str, kind: &str, body: &[u8]) -> anyhow::Result<Vec<u8>> {
        let mut line = self.reach.open()?;
        line.sock.set_read_timeout(Some(ANSWER))?;
        line.sock.set_write_timeout(Some(ANSWER))?;
        let mut head = format!("{method} {path} HTTP/1.0\r\nHost: dibs\r\nAccept-Encoding: gzip\r\nAuthorization: Bearer {}\r\n", self.key);
        if method == "POST" {
            head += &format!("Content-Type: {kind}\r\nContent-Length: {}\r\n", body.len());
        }
        line.write_all(format!("{head}\r\n").as_bytes())?;
        line.write_all(body)?;
        line.flush()?;
        // A cut connection is an error here, never a short answer.
        let mut all = Vec::new();
        line.take(BIGGEST).read_to_end(&mut all)?;
        answer(&all)
    }
}

fn answer(all: &[u8]) -> anyhow::Result<Vec<u8>> {
    let mut headers = [httparse::EMPTY_HEADER; 32];
    let mut head = httparse::Response::new(&mut headers);
    let httparse::Status::Complete(start) = head.parse(all)? else { bail!("The answer was cut short.") };
    let code = head.code.unwrap_or(0);
    let header = |name: &str| head.headers.iter().find(|h| h.name.eq_ignore_ascii_case(name)).map(|h| h.value);
    let mut body = all[start..].to_vec();
    if let Some(n) = header("content-length").and_then(|v| std::str::from_utf8(v).ok()?.parse::<usize>().ok()) {
        ensure!(body.len() == n, "The answer was cut short.");
    }
    if header("content-encoding") == Some(b"gzip") {
        let mut words = Vec::new();
        GzDecoder::new(&body[..]).take(BIGGEST).read_to_end(&mut words)?;
        body = words;
    }
    if code == 200 {
        return Ok(body);
    }
    let why = serde_json::from_slice::<Value>(&body).ok().and_then(|v| Some(v["error"].as_str()?.to_string()));
    let why = why.unwrap_or_else(|| if code == 404 { "dibs on that PC is too old for this. Update it there.".into() } else { format!("dibs on that PC answered {code}.") });
    Err(Refused { code, why }.into())
}
