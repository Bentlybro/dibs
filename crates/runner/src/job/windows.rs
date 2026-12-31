//! A Windows job object. Windows ends everything in it when the app closes,
//! also after a crash.

use std::{
    io::{Error, Result},
    mem::size_of,
    os::windows::io::AsRawHandle,
    process::{Child, Command},
    ptr::null,
};

use windows_sys::Win32::{
    Foundation::{CloseHandle, HANDLE},
    System::JobObjects::*,
};

pub struct Job(HANDLE);

// A job handle may be used from any thread.
unsafe impl Send for Job {}
unsafe impl Sync for Job {}

impl Job {
    pub fn start(cmd: &mut Command) -> Result<(Child, Self)> {
        let mut child = cmd.spawn()?;
        match Self::hold(&child) {
            Ok(job) => Ok((child, job)),
            Err(e) => {
                let _ = child.kill();
                Err(e)
            }
        }
    }

    fn hold(child: &Child) -> Result<Self> {
        // SAFETY: plain Win32 calls on a handle we own and a live child.
        unsafe {
            let handle = CreateJobObjectW(null(), null());
            if handle.is_null() {
                return Err(Error::last_os_error());
            }
            let job = Job(handle);
            let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
            info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
            let size = size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32;
            if SetInformationJobObject(handle, JobObjectExtendedLimitInformation, (&raw const info).cast(), size) == 0
                || AssignProcessToJobObject(handle, child.as_raw_handle()) == 0
            {
                return Err(Error::last_os_error());
            }
            Ok(job)
        }
    }

    pub fn kill(&self) {
        // SAFETY: the handle is ours and still open.
        unsafe { TerminateJobObject(self.0, 1) };
    }
}

impl Drop for Job {
    fn drop(&mut self) {
        // SAFETY: closed once, here.
        unsafe { CloseHandle(self.0) };
    }
}
