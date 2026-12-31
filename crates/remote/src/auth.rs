use sha2::{Digest, Sha256};

/// SHA-256 in hex.
pub fn hash(bytes: &[u8]) -> String {
    Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// Too long to guess: two random UUIDs hold 244 random bits.
pub fn secret() -> String {
    format!("{}{}", uuid::Uuid::new_v4().simple(), uuid::Uuid::new_v4().simple())
}

/// Short, and different whenever `it` is.
pub fn rev(it: &impl serde::Serialize) -> anyhow::Result<String> {
    Ok(hash(&serde_json::to_vec(it)?)[..16].into())
}
