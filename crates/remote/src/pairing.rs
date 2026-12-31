use std::sync::Mutex;

use crate::auth;

/// The code on screen, while there is one.
#[derive(Default)]
pub struct Pairing(Mutex<Option<String>>);

impl Pairing {
    pub fn open(&self, addresses: &[String], port: u16, fingerprint: &str) -> String {
        // Short, so the picture stays easy to scan. It lives for one use.
        let code = uuid::Uuid::new_v4().simple().to_string();
        let text = format!("dibs://pair?at={}&port={port}&cert={fingerprint}&code={code}", addresses.join(","));
        *self.0.lock().unwrap() = Some(code);
        text
    }

    pub fn close(&self) {
        *self.0.lock().unwrap() = None;
    }

    pub fn is_open(&self) -> bool {
        self.0.lock().unwrap().is_some()
    }

    /// Each code works once.
    pub fn redeem(&self, code: &str) -> bool {
        self.0.lock().unwrap().take_if(|c| auth::hash(c.as_bytes()) == auth::hash(code.as_bytes())).is_some()
    }
}
