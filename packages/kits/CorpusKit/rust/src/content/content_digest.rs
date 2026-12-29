// content_digest.rs: `content_digest`, the content digest of UTF-8 text.

use super::content_digest_bytes;

/// Deterministic content digest — lowercase SHA-256 hex over UTF-8 text.
pub fn content_digest(text: &str) -> String {
    content_digest_bytes(text.as_bytes())
}
