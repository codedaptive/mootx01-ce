//! `client_proof`: the SCRAM-SHA-256 client proof.
//!
//! No test file of its own: scram_keys_tests.rs's `rfc_7677_vector` pins it
//! against RFC 7677's worked proof.

use super::hmac_sha256::hmac_sha256;

/// `ClientProof = ClientKey XOR HMAC(StoredKey, AuthMessage)` (RFC 5802 § 3);
/// `None` when the HMAC fails (Swift's `clientProof` returns nil).
/// `verify_proof` calls it with a proof in place of the client key, which
/// gives the client key back.
pub(super) fn client_proof(client_key: &[u8; 32], stored_key: &[u8], auth_message: &[u8]) -> Option<[u8; 32]> {
    let mut proof = hmac_sha256(stored_key, auth_message)?;
    proof.iter_mut().zip(client_key).for_each(|(byte, key)| *byte ^= key);
    Some(proof)
}
