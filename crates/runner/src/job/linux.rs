//! Linux has no job objects, and Claude puts the commands it runs in groups of
//! their own. So every run gets a mark in its environment, which all it starts
//! inherits, and we end whatever carries that mark.

use std::{
    fs,
    io::Result,
    os::unix::process::CommandExt,
    process::{Child, Command},
    thread::sleep,
    time::Duration,
};

const MARK: &str = "DIBS_RUN";

pub struct Job(String);

impl Job {
    pub fn start(cmd: &mut Command) -> Result<(Child, Self)> {
        let id = uuid::Uuid::new_v4().to_string();
        cmd.env(MARK, &id);
        // SAFETY: `prctl` is a bare system call, fine between fork and exec.
        // Linux sends this signal when the thread that started Claude ends, and
        // that thread follows Claude until it is done.
        unsafe {
            cmd.pre_exec(|| match libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM) {
                0 => Ok(()),
                _ => Err(std::io::Error::last_os_error()),
            });
        }
        Ok((cmd.spawn()?, Self(format!("{MARK}={id}"))))
    }

    pub fn kill(&self) {
        // Something may start one more program while we look, so look again
        // until nothing is left.
        for _ in 0..50 {
            let left = self.members();
            if left.is_empty() {
                return;
            }
            for pid in left {
                // SAFETY: a plain system call.
                unsafe { libc::kill(pid, libc::SIGKILL) };
            }
            sleep(Duration::from_millis(5));
        }
    }

    /// Programs that ended but weren't cleaned up yet have no environment.
    fn members(&self) -> Vec<libc::pid_t> {
        let all = fs::read_dir("/proc").into_iter().flatten().flatten();
        all.filter_map(|e| e.file_name().to_str()?.parse().ok())
            .filter(|pid| fs::read(format!("/proc/{pid}/environ")).is_ok_and(|e| e.split(|b| *b == 0).any(|v| v == self.0.as_bytes())))
            .collect()
    }
}
