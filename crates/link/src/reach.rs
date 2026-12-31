//! Finding the other PC: it has several addresses, and only some work from here.

use std::{
    net::{IpAddr, SocketAddr, TcpStream},
    sync::{Arc, Mutex, mpsc},
    thread,
    time::Duration,
};

use anyhow::Context;
use rustls::{ClientConfig, ClientConnection, StreamOwned, pki_types::ServerName};

const CONNECT: Duration = Duration::from_secs(3);
const PROVE: Duration = Duration::from_secs(5);

pub type Line = StreamOwned<ClientConnection, TcpStream>;

pub struct Reach {
    addresses: Mutex<Vec<String>>,
    /// The one that worked last.
    at: Mutex<Option<IpAddr>>,
    port: u16,
    tls: Arc<ClientConfig>,
}

impl Reach {
    pub fn new(addresses: Vec<String>, port: u16, tls: Arc<ClientConfig>) -> Self {
        Self { addresses: Mutex::new(addresses), at: Mutex::new(None), port, tls }
    }

    pub fn learn(&self, addresses: Vec<String>) {
        *self.addresses.lock().unwrap() = addresses;
    }

    pub fn open(&self) -> anyhow::Result<Line> {
        let last = *self.at.lock().unwrap();
        if let Some(line) = last.and_then(|ip| shake(SocketAddr::new(ip, self.port), &self.tls).ok()) {
            return Ok(line);
        }
        let (ip, line) = self.race().context("It can't be reached. Is it on, with dibs open?")?;
        *self.at.lock().unwrap() = Some(ip);
        Ok(line)
    }

    /// Try them all at once. Something else may answer on one of them, so only
    /// a PC that proves it is the right one counts.
    fn race(&self) -> Option<(IpAddr, Line)> {
        let (tell, first) = mpsc::channel();
        for ip in self.addresses.lock().unwrap().iter().filter_map(|a| a.parse::<IpAddr>().ok()) {
            let (tell, tls, at) = (tell.clone(), self.tls.clone(), SocketAddr::new(ip, self.port));
            thread::spawn(move || {
                if let Ok(line) = shake(at, &tls) {
                    let _ = tell.send((ip, line));
                }
            });
        }
        drop(tell);
        first.recv().ok()
    }
}

fn shake(at: SocketAddr, tls: &Arc<ClientConfig>) -> anyhow::Result<Line> {
    let mut tcp = TcpStream::connect_timeout(&at, CONNECT)?;
    tcp.set_read_timeout(Some(PROVE))?;
    tcp.set_write_timeout(Some(PROVE))?;
    let mut tls = ClientConnection::new(tls.clone(), ServerName::try_from("dibs")?)?;
    while tls.is_handshaking() {
        tls.complete_io(&mut tcp)?;
    }
    Ok(StreamOwned::new(tls, tcp))
}

#[cfg(test)]
mod tests {
    use std::{net::TcpListener, time::Instant};

    use super::*;

    #[test]
    fn something_else_that_answers_is_not_it() {
        let other = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = other.local_addr().unwrap().port();
        thread::spawn(move || {
            // It picks up, and hangs up.
            while let Ok((tcp, _)) = other.accept() {
                drop(tcp);
            }
        });
        let tls = crate::pin::config(&"0".repeat(64)).unwrap();
        let reach = Reach::new(vec!["127.0.0.1".into(), "not an address".into()], port, tls);
        let start = Instant::now();
        assert!(reach.open().is_err() && reach.at.lock().unwrap().is_none());
        assert!(start.elapsed() < PROVE);
    }
}
