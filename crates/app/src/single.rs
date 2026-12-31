use std::fs::{File, TryLockError};

use dibs_core::paths;

/// Hold the returned file for as long as the app runs. `None` means another
/// copy is open. The system frees the lock even after a crash.
pub fn claim() -> anyhow::Result<Option<File>> {
    let path = paths::lock_file();
    paths::make_private(&paths::home())?;
    let file = File::create(path)?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(e.into()),
    }
}

/// The Windows installer looks for this name, and asks you to close dibs first
/// instead of cutting off your workers. Windows drops it when dibs ends.
#[cfg(windows)]
pub fn tell_installer() {
    let name: Vec<u16> = "dibs-is-open\0".encode_utf16().collect();
    // SAFETY: the name ends in a zero and lives until the call is done.
    unsafe { windows_sys::Win32::System::Threading::CreateMutexW(std::ptr::null(), 0, name.as_ptr()) };
}

#[cfg(not(windows))]
pub fn tell_installer() {}
