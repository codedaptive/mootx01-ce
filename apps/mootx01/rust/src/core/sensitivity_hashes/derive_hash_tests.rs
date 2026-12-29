// codechi:test zit
use super::*;
use crate::core::sensitivity_hashes::hex_enc;

/// derive_hash is PBKDF2-HMAC-SHA256 at PBKDF2_ITERATIONS with a 32-byte
/// output. Expected bytes from Python's hashlib.pbkdf2_hmac('sha256', ...),
/// an implementation independent of this crate (it reproduces both RFC 7914
/// §11 PBKDF2-HMAC-SHA256 vectors exactly).
#[test]
fn derive_hash_matches_independent_pbkdf2_hmac_sha256_vector() {
    assert_eq!(PBKDF2_ITERATIONS, 1_000, "the vector below is for the unit-test count");
    let salt: [u8; SALT_LEN] = core::array::from_fn(|i| i as u8); // 0x00..=0x1f
    assert_eq!(
        hex_enc(&derive_hash("correct horse battery staple", &salt).unwrap()),
        "22c37d144ef39fba5ac507f839d901d04719c150d9ea44177a60adf6c8b073f8"
    );
}

/// Determinism: same password + same salt → same hash, always.
#[test]
fn derive_hash_is_deterministic() {
    let salt = [0x42u8; SALT_LEN];
    let h1 = derive_hash("test-password", &salt).unwrap();
    let h2 = derive_hash("test-password", &salt).unwrap();
    assert_eq!(h1, h2);
}

/// Different salts produce different hashes for the same password.
#[test]
fn different_salts_produce_different_hashes() {
    let salt_a = [0x01u8; SALT_LEN];
    let salt_b = [0x02u8; SALT_LEN];
    let h_a = derive_hash("password", &salt_a).unwrap();
    let h_b = derive_hash("password", &salt_b).unwrap();
    assert_ne!(h_a, h_b);
}
