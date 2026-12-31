use std::{
    io::{BufRead, BufReader, Read},
    process::{Command, Stdio},
    sync::mpsc,
    thread,
    time::Duration,
};

use super::Job;

/// A program that starts another one, which holds on to the output.
fn nested() -> Command {
    if cfg!(windows) {
        let mut cmd = Command::new("cmd");
        cmd.args(["/c", "echo up& ping -n 60 127.0.0.1"]);
        return cmd;
    }
    // `setsid` takes it out of the group, as Claude does with its commands.
    let mut cmd = Command::new("sh");
    cmd.args(["-c", "setsid sleep 60 & echo up; wait"]);
    cmd
}

#[test]
fn everything_it_started_ends_too() {
    let (mut child, job) = Job::start(nested().stdout(Stdio::piped())).unwrap();
    let mut out = BufReader::new(child.stdout.take().unwrap());
    let mut first = String::new();
    out.read_line(&mut first).unwrap();
    assert_eq!(first.trim(), "up");
    thread::sleep(Duration::from_millis(200));

    job.kill();
    assert!(!child.wait().unwrap().success());
    // The output only closes once nobody holds it any more.
    let (done, closed) = mpsc::channel();
    thread::spawn(move || {
        let _ = out.read_to_end(&mut Vec::new());
        let _ = done.send(());
    });
    closed.recv_timeout(Duration::from_secs(10)).expect("something it started is still running");
}
