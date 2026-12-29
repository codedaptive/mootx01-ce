//! `keyed_hmac_sha256`: an HMAC-SHA256 instance keyed once, so PBKDF2 can
//! clone it for each round instead of keying again.

use hmac::{Hmac, KeyInit};
use sha2_0_11::Sha256;

/// HMAC-SHA256 keyed with `key` by the `hmac` crate, which does all of the
/// keying (RFC 2104 § 2: a key longer than a block is hashed, a shorter one
/// padded). `None` when the crate refuses the key; Swift's primitives return
/// nil the same way.
pub(super) fn keyed_hmac_sha256(key: &[u8]) -> Option<Hmac<Sha256>> {
    <Hmac<Sha256> as KeyInit>::new_from_slice(key).ok()
}

#[cfg(test)] #[path = "keyed_hmac_sha256_tests.rs"] mod tests;
