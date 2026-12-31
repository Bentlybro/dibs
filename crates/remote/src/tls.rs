//! This PC's own certificate. The phone learns its fingerprint from the code on
//! screen and trusts nothing else, so nobody can pose as this PC.

use std::{fs, path::Path, sync::Arc};

use anyhow::Context;
use axum_server::tls_rustls::RustlsConfig;
use dibs_core::paths;
use rustls::{
    ServerConfig,
    crypto::ring,
    pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer},
};

use crate::auth;

pub struct Identity {
    pub config: RustlsConfig,
    pub fingerprint: String,
}

pub fn identity() -> anyhow::Result<Identity> {
    let (cert, key) = load_or_create(&paths::home().join("phone"))?;
    let fingerprint = auth::hash(&cert);
    // It lacks only post-quantum keys, and the alternative needs a C build.
    #[allow(deprecated)]
    let ring = ring::default_provider();
    let mut config = ServerConfig::builder_with_provider(Arc::new(ring))
        .with_safe_default_protocol_versions()?
        .with_no_client_auth()
        .with_single_cert(vec![CertificateDer::from(cert)], PrivateKeyDer::from(PrivatePkcs8KeyDer::from(key)))?;
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(Identity { config: RustlsConfig::from_config(Arc::new(config)), fingerprint })
}

fn load_or_create(dir: &Path) -> anyhow::Result<(Vec<u8>, Vec<u8>)> {
    let (cert, key) = (dir.join("cert.der"), dir.join("key.der"));
    if let (Ok(c), Ok(k)) = (fs::read(&cert), fs::read(&key)) {
        return Ok((c, k));
    }
    let made = rcgen::generate_simple_self_signed(vec!["dibs".to_string()])?;
    let (c, k) = (made.cert.der().to_vec(), made.signing_key.serialize_der());
    fs::create_dir_all(dir)?;
    fs::write(&key, &k).and_then(|()| fs::write(&cert, &c)).context("Could not save this PC's certificate.")?;
    Ok((c, k))
}
