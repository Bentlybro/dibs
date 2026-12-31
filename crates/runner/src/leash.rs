use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};

use crate::job::Job;

/// Lets the scheduler stop a run from outside.
#[derive(Default)]
pub struct Leash {
    job: Mutex<Option<Arc<Job>>>,
    /// You pressed Stop.
    pub stopped: AtomicBool,
    /// The app is closing.
    pub closing: AtomicBool,
}

impl Leash {
    pub fn pull(&self) {
        if let Some(job) = self.job.lock().unwrap().as_ref() {
            job.kill();
        }
    }

    pub fn cut(&self) -> bool {
        self.stopped.load(Ordering::SeqCst) || self.closing.load(Ordering::SeqCst)
    }

    pub fn attach(&self, job: Arc<Job>) {
        *self.job.lock().unwrap() = Some(job.clone());
        // Stop may have been pressed while the process was starting.
        if self.cut() {
            job.kill();
        }
    }
}
