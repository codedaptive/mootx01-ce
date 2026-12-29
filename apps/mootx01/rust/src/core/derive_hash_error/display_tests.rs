// codechi:test zut
use super::*;

#[test]
fn derive_hash_error_display_names_the_failure() {
    assert_eq!(
        DeriveHashError::NoDerivedKey.to_string(),
        "the password hash could not be derived: PBKDF2 returned no key"
    );
}
