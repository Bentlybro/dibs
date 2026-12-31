//! A leash for a worker: it and everything it started end together.

#[cfg(target_os = "linux")]
mod linux;
#[cfg(windows)]
mod windows;

#[cfg(target_os = "linux")]
pub use linux::Job;
#[cfg(windows)]
pub use windows::Job;

#[cfg(test)]
mod tests;
