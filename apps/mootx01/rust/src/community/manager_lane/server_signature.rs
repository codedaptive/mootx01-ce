//! `server_signature`: the SCRAM-SHA-256 server signature.
//!
//! No test file of its own: scram_keys_tests.rs's `rfc_7677_vector` pins it
//! against RFC 7677's worked signature.

use super::hmac_sha256::hmac_sha256;

/// `ServerSignature = HMAC(ServerKey, AuthMessage)` (RFC 5802 § 3); `None`
/// when the HMAC fails (Swift's `serverSignature` returns nil).
pub(super) fn server_signature(server_key: &[u8], auth_message: &[u8]) -> Option<[u8; 32]> {
    hmac_sha256(server_key, auth_message)
}
