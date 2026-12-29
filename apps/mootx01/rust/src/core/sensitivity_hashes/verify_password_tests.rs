// codechi:test zit
use super::*;
use crate::core::sensitivity_hashes::derive_hash;

/// Correct password verifies.
#[test]
fn verify_password_correct_returns_true() {
    let salt = [0x1au8; SALT_LEN];
    let hash = derive_hash("correct-horse-battery-staple", &salt).unwrap();
    assert!(verify_password("correct-horse-battery-staple", &salt, &hash).unwrap());
}

/// Wrong password does not verify.
#[test]
fn verify_password_wrong_returns_false() {
    let salt = [0x1bu8; SALT_LEN];
    let hash = derive_hash("the-real-password", &salt).unwrap();
    assert!(!verify_password("wrong-password", &salt, &hash).unwrap());
}
