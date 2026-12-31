//! A pretend phone and the real link.

use std::{fs, path::Path, sync::OnceLock};

use dibs_core::{Project, Store, paths};
use dibs_remote::Remote;
use dibs_runner::Runner;
use serde_json::Value;

pub fn link() -> &'static (Runner, Remote) {
    static LINK: OnceLock<(Runner, Remote)> = OnceLock::new();
    LINK.get_or_init(|| {
        let home = Path::new(env!("CARGO_TARGET_TMPDIR")).join("phone");
        let _ = fs::remove_dir_all(&home);
        // SAFETY: runs once, before any other thread of ours reads the environment.
        unsafe { std::env::set_var("DIBS_HOME", &home) };
        let runner = Runner::start(paths::db_file()).unwrap();
        let remote = Remote::start_at(paths::db_file(), runner.handle(), ([127, 0, 0, 1], 0).into()).unwrap();
        (runner, remote)
    })
}

pub struct Phone {
    pub http: ureq::Agent,
    pub key: String,
}

impl Phone {
    pub fn stranger() -> Self {
        let tls = ureq::tls::TlsConfig::builder().disable_verification(true).build();
        let http = ureq::Agent::config_builder().tls_config(tls).http_status_as_error(false).build().into();
        Self { http, key: "none".into() }
    }

    pub fn url(path: &str) -> String {
        format!("https://127.0.0.1:{}{path}", link().1.port())
    }

    pub fn get(&self, path: &str) -> (u16, Value) {
        let mut r = self.http.get(Self::url(path)).header("Authorization", format!("Bearer {}", self.key)).call().unwrap();
        (r.status().as_u16(), r.body_mut().read_json().unwrap())
    }

    pub fn post(&self, path: &str, body: Value) -> (u16, Value) {
        let auth = format!("Bearer {}", self.key);
        let mut r = self.http.post(Self::url(path)).header("Authorization", auth).send_json(body).unwrap();
        (r.status().as_u16(), r.body_mut().read_json().unwrap())
    }
}

pub fn project(name: &str) -> (Store, Project) {
    link();
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("folders").join(name);
    fs::create_dir_all(&dir).unwrap();
    let store = Store::open(&paths::db_file()).unwrap();
    let p = store.add_project(&dir).unwrap();
    (store, p)
}

pub fn paired(store: &Store) -> Phone {
    // The same thing pairing stores, without needing the one code on screen.
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    use sha2::{Digest, Sha256};
    let key = format!("key-{}", N.fetch_add(1, std::sync::atomic::Ordering::SeqCst));
    let hash: String = Sha256::digest(key.as_bytes()).iter().map(|b| format!("{b:02x}")).collect();
    store.add_phone(&key, &hash).unwrap();
    Phone { key, ..Phone::stranger() }
}
