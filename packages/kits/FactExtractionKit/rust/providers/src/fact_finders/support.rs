//! What the package's load and its other readers share: the SHA-256 text and the level map refusal.
use sha2::{Digest, Sha256};

pub(super) fn sha256(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// The level map refusal's text, as the package load's `String` reasons carry it.
pub(super) fn level_map_refusal_text() -> String {
    "invalid finder level map".to_string()
}
