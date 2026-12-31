//! Runs one headless Claude and hands over what it does, as it happens.

use std::{
    io::{BufRead, BufReader, Read, Write},
    process::{Command, Stdio},
    sync::Arc,
    thread,
};

use anyhow::Context;

use crate::{
    job::Job,
    leash::Leash,
    stream::{Item, Parser},
};

pub struct Exit {
    pub ok: bool,
    pub errors: String,
}

pub fn follow(
    mut cmd: Command,
    prompt: String,
    leash: &Leash,
    mut each: impl FnMut(Item) -> anyhow::Result<()>,
) -> anyhow::Result<Exit> {
    let (mut child, job) = Job::start(cmd.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()))
        .context("could not start Claude Code. Open Help in dibs to see what is missing")?;
    let job = Arc::new(job);
    leash.attach(job.clone());

    let mut stdin = child.stdin.take().context("no stdin")?;
    let stdout = child.stdout.take().context("no stdout")?;
    let mut stderr = child.stderr.take().context("no stderr")?;
    thread::spawn(move || {
        let _ = stdin.write_all(prompt.as_bytes());
    });
    let errors = thread::spawn(move || {
        let mut bytes = Vec::new();
        let _ = stderr.read_to_end(&mut bytes);
        String::from_utf8_lossy(&bytes).trim().to_string()
    });
    // Once Claude exits, end anything it left behind; those programs would
    // otherwise hold the pipes open and we would read forever.
    let waiter = thread::spawn(move || {
        let status = child.wait();
        job.kill();
        status
    });

    let read = read_all(stdout, &mut each);
    if read.is_err() {
        leash.pull();
    }
    let ok = waiter.join().ok().and_then(Result::ok).is_some_and(|s| s.success());
    let errors = errors.join().unwrap_or_default();
    read?;
    Ok(Exit { ok, errors })
}

fn read_all(stdout: impl Read, each: &mut impl FnMut(Item) -> anyhow::Result<()>) -> anyhow::Result<()> {
    let mut parser = Parser::default();
    let mut reader = BufReader::new(stdout);
    let mut line = Vec::new();
    loop {
        line.clear();
        if reader.read_until(b'\n', &mut line)? == 0 {
            return Ok(());
        }
        for item in parser.line(&String::from_utf8_lossy(&line)) {
            each(item)?;
        }
    }
}
