//! Another PC with dibs on it, and the code that connects to it.

use serde::{Deserialize, Serialize};

const MOST_ADDRESSES: usize = 16;

/// What the other PC's Phone window says.
#[derive(Clone, Debug, PartialEq)]
pub struct Invite {
    pub addresses: Vec<String>,
    pub port: u16,
    pub cert: String,
    pub code: String,
}

impl Invite {
    pub fn parse(text: &str) -> Option<Self> {
        let query = text.trim().strip_prefix("dibs://pair?")?;
        let part = |name: &str| query.split('&').find_map(|p| p.strip_prefix(name)?.strip_prefix('='));
        let addresses: Vec<String> = part("at")?.split(',').filter(|a| !a.is_empty()).map(Into::into).collect();
        let (cert, code) = (part("cert")?, part("code")?);
        let good = !addresses.is_empty() && cert.len() == 64 && !code.is_empty();
        good.then_some(Self { addresses, port: part("port")?.parse().ok()?, cert: cert.into(), code: code.into() })
    }
}

/// A PC this one is connected to.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pc {
    pub name: String,
    pub addresses: Vec<String>,
    pub port: u16,
    /// The fingerprint of its certificate. Nothing else is trusted.
    pub cert: String,
    pub key: String,
}

impl Pc {
    /// Add new addresses but keep the old: Tailscale may only be off for now.
    pub fn learn(&mut self, addresses: &[String]) {
        let old = std::mem::replace(&mut self.addresses, addresses.to_vec());
        self.addresses.extend(old.into_iter().filter(|a| !addresses.contains(a)));
        self.addresses.truncate(MOST_ADDRESSES);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_code_and_nothing_else() {
        let cert = "a".repeat(64);
        let text = format!(" dibs://pair?at=192.168.0.2,100.70.1.2&port=8757&cert={cert}&code=c0de \n");
        let i = Invite::parse(&text).unwrap();
        assert_eq!((i.addresses.len(), i.port, i.code.as_str()), (2, 8757, "c0de"));
        for bad in ["", "hello", "dibs://pair?at=&port=1&cert=a&code=b", &text.replace("8757", "x")] {
            assert_eq!(Invite::parse(bad), None, "{bad}");
        }
    }

    #[test]
    fn new_addresses_come_first_and_old_ones_stay() {
        let mut pc = Pc { name: "a".into(), addresses: vec!["1".into(), "2".into()], port: 1, cert: "".into(), key: "".into() };
        pc.learn(&["3".into(), "2".into()]);
        assert_eq!(pc.addresses, ["3", "2", "1"]);
    }
}
