//! `hmac_sha256`: HMAC-SHA256 (RFC 2104).

use super::keyed_hmac_sha256::keyed_hmac_sha256;
use hmac::Mac;

/// HMAC-SHA256 of `message` under `key`, of any length; `None` when the
/// `hmac` crate refuses the key (Swift's `hmacSHA256` returns nil).
pub(super) fn hmac_sha256(key: &[u8], message: &[u8]) -> Option<[u8; 32]> {
    Some(keyed_hmac_sha256(key)?.chain_update(message).finalize().into_bytes().into())
}

#[cfg(test)] #[path = "hmac_sha256_tests.rs"] mod tests;
