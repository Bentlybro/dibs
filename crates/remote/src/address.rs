//! Where a phone may find this PC: at home, or over Tailscale.

use std::net::{IpAddr, Ipv4Addr};

/// Home network first, then Tailscale. The phone tries them all, and only this
/// PC has the right certificate, so an extra address does no harm.
pub fn all() -> Vec<String> {
    let mut found: Vec<Ipv4Addr> = if_addrs::get_if_addrs()
        .unwrap_or_default()
        .into_iter()
        .filter_map(|i| match i.ip() {
            IpAddr::V4(ip) if ip.is_private() || is_tailscale(ip) => Some(ip),
            _ => None,
        })
        .collect();
    found.sort_by_key(|ip| (is_tailscale(*ip), !ip.is_private(), ip.octets()[0] != 192, *ip));
    found.dedup();
    found.iter().map(Ipv4Addr::to_string).collect()
}

/// Tailscale hands out addresses from 100.64.0.0/10.
fn is_tailscale(ip: Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();
    a == 100 && (64..128).contains(&b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_tailscale() {
        assert!(is_tailscale("100.92.1.2".parse().unwrap()));
        assert!(!is_tailscale("100.20.1.2".parse().unwrap()) && !is_tailscale("192.168.0.2".parse().unwrap()));
    }
}
