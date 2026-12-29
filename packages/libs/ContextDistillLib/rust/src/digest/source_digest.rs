//! `source_digest`: SHA-256 hex digest of the source text.

use substrate_kernel::sha256;

/// SHA-256 hex digest of `content` as UTF-8 (Python `hashlib.sha256(...).hexdigest()`).
///
/// The result is a 64-character lowercase hex string.
pub fn source_digest(content: &str) -> String {
    let hash_bytes = sha256::hash(content.as_bytes());
    // Format each byte as two lowercase hex digits — mirrors Python's
    // `hexdigest()` which always uses lowercase and zero-pads.
    hash_bytes.iter().map(|b| format!("{:02x}", b)).collect()
}
