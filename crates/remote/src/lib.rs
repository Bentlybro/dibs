//! Lets your phone see and use the board. Everything is encrypted, and only
//! phones that scanned the code in the window get in.

mod address;
mod auth;
mod board;
mod earlier;
mod pairing;
mod phone_app;
mod routes;
mod state;
mod tls;

use std::{
    net::{SocketAddr, TcpListener},
    path::PathBuf,
    sync::Arc,
    thread::{self, JoinHandle},
    time::Duration,
};

use anyhow::Context;
use dibs_core::Store;
use dibs_runner::Handle;

use state::State;

pub const PORT: u16 = 8757;

/// Answers phones until dropped.
pub struct Remote {
    state: Arc<State>,
    server: axum_server::Handle<SocketAddr>,
    thread: Option<JoinHandle<()>>,
}

impl Remote {
    /// `DIBS_LISTEN` overrides where it listens; tests keep to this PC with it.
    pub fn start(db: PathBuf, runner: Handle) -> anyhow::Result<Self> {
        let at = std::env::var("DIBS_LISTEN").ok().and_then(|v| v.parse().ok());
        Self::start_at(db, runner, at.unwrap_or(SocketAddr::from(([0, 0, 0, 0], PORT))))
    }

    pub fn start_at(db: PathBuf, runner: Handle, at: SocketAddr) -> anyhow::Result<Self> {
        let identity = tls::identity()?;
        let listener = TcpListener::bind(at).with_context(|| format!("Port {} is in use by another program.", at.port()))?;
        listener.set_nonblocking(true)?;
        let port = listener.local_addr()?.port();
        let state = Arc::new(State::new(Store::open(&db)?, runner, port, identity.fingerprint.clone()));
        let runtime = tokio::runtime::Builder::new_multi_thread().worker_threads(2).enable_all().build()?;
        let inside = runtime.enter();
        let server = axum_server::Handle::new();
        let service = axum_server::from_tcp_rustls(listener, identity.config)?
            .handle(server.clone())
            .serve(routes::all(state.clone()).into_make_service());
        drop(inside);
        let thread = thread::spawn(move || {
            let _ = runtime.block_on(service);
            runtime.shutdown_timeout(Duration::from_secs(2));
        });
        Ok(Self { state, server, thread: Some(thread) })
    }

    pub fn port(&self) -> u16 {
        self.state.port
    }

    /// The text for the code on screen. It lets one phone in, once, until
    /// `close_pairing`.
    pub fn open_pairing(&self) -> String {
        self.state.pairing.open(&address::all(), self.state.port, &self.state.fingerprint)
    }

    /// False once a phone has used the code.
    pub fn is_pairing(&self) -> bool {
        self.state.pairing.is_open()
    }

    pub fn close_pairing(&self) {
        self.state.pairing.close();
    }
}

impl Drop for Remote {
    fn drop(&mut self) {
        self.server.shutdown();
        if let Some(t) = self.thread.take() {
            let _ = t.join();
        }
    }
}
