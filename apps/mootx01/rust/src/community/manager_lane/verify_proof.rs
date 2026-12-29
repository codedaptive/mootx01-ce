//! `verify_proof`: checks a SCRAM-SHA-256 client proof against a StoredKey.

use super::client_proof::client_proof;
use super::constant_time_equal::constant_time_equal;
use super::sha256::sha256;

/// Recovers `ClientKey = proof XOR HMAC(StoredKey, AuthMessage)` and checks
/// that `SHA-256(ClientKey)` equals `stored_key` in constant time. False when
/// the proof or the stored key is not 32 bytes, or when the HMAC fails.
pub(super) fn verify_proof(proof: &[u8], stored_key: &[u8], auth_message: &[u8]) -> bool {
    let Ok(proof) = <&[u8; 32]>::try_from(proof) else { return false };
    stored_key.len() == 32
        && client_proof(proof, stored_key, auth_message)
            .is_some_and(|client_key| constant_time_equal(&sha256(&client_key), stored_key))
}

#[cfg(test)] #[path = "verify_proof_tests.rs"] mod tests;
