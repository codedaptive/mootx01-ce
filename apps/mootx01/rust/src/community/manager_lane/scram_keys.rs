//! `scram_keys`: the SCRAM-SHA-256 key schedule.

use super::hmac_sha256::hmac_sha256;
use super::scram_key_set::ScramKeySet;
use super::sha256::sha256;

/// RFC 5802 § 3: `ClientKey = HMAC(SaltedPassword, "Client Key")`,
/// `StoredKey = SHA-256(ClientKey)`, `ServerKey = HMAC(SaltedPassword, "Server Key")`.
/// `None` when an HMAC fails (Swift's `keys` returns nil).
pub(super) fn scram_keys(salted_password: &[u8]) -> Option<ScramKeySet> {
    let client_key = hmac_sha256(salted_password, b"Client Key")?;
    Some(ScramKeySet {
        client_key,
        stored_key: sha256(&client_key),
        server_key: hmac_sha256(salted_password, b"Server Key")?,
    })
}

#[cfg(test)] #[path = "scram_keys_tests.rs"] mod tests;
