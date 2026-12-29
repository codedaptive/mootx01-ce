// codechi:test zit
use super::*;

/// A credential minted for a password verifies it and nothing else, and
/// two mints of the same password carry different salts.
#[test]
fn for_password_mints_a_fresh_salt_and_verifies() {
    let a = TierHash::for_password("owner-secret").unwrap();
    let b = TierHash::for_password("owner-secret").unwrap();
    assert!(a.verify("owner-secret").unwrap());
    assert!(!a.verify("owner-secreT").unwrap());
    assert_ne!(a.salt, b.salt, "every set mints its own salt");
}
