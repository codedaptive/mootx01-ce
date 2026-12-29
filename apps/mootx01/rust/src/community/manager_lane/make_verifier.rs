//! `make_verifier`: what moot-mgr computes for a setup.

use super::manager_lane_verifier::ManagerLaneVerifier;
use super::normalize_password::normalize_password;
use super::pbkdf2_sha256::pbkdf2_sha256;
use super::scram_keys::scram_keys;

/// The verifier for `password` under `salt` and `iterations`: `StoredKey` and
/// `ServerKey` from PBKDF2-HMAC-SHA256 of `Normalize(password)`. `None` for a
/// count of 0, which PBKDF2 does not define, or when a primitive fails, as
/// Swift's `makeVerifier` returns nil.
pub fn make_verifier(password: &str, salt: &[u8], iterations: u32) -> Option<ManagerLaneVerifier> {
    let salted = pbkdf2_sha256(&normalize_password(password), salt, iterations, ManagerLaneVerifier::KEY_BYTES)?;
    let keys = scram_keys(&salted)?;
    Some(ManagerLaneVerifier {
        algorithm: ManagerLaneVerifier::ALGORITHM.into(),
        iterations: i64::from(iterations),
        salt: salt.to_vec(),
        stored_key: keys.stored_key.to_vec(),
        server_key: keys.server_key.to_vec(),
    })
}

#[cfg(test)] #[path = "make_verifier_tests.rs"] mod tests;
