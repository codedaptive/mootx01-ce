// codechi:test rit
use super::*;
use super::super::test_support::{never, with_secret};

#[test]
fn verify_owner_accepts_the_tier_password_only() {
    let dir = tempfile::tempdir().expect("tempdir");
    with_secret(dir.path(), "s3cret");
    verify_owner(SensitivityTier::Secret, dir.path(), |prompt| {
        assert_eq!(prompt, "Secret-tier password: ");
        Ok("s3cret".into())
    })
    .expect("correct password");
    assert!(matches!(
        verify_owner(SensitivityTier::Secret, dir.path(), |_| Ok("guess".into())),
        Err(OwnerAuthError::WrongPassword)
    ));
    // The other tier is sealed: refused without a prompt.
    assert!(matches!(
        verify_owner(SensitivityTier::Restricted, dir.path(), never),
        Err(OwnerAuthError::NotConfigured(SensitivityTier::Restricted))
    ));
}

#[test]
fn verify_owner_refuses_a_corrupt_sidecar_without_prompting() {
    let dir = tempfile::tempdir().expect("tempdir");
    std::fs::write(sensitivity_hashes::hashes_path(dir.path()), b"{").unwrap();
    assert!(matches!(
        verify_owner(SensitivityTier::Secret, dir.path(), never),
        Err(OwnerAuthError::Corrupt(_))
    ));
}

#[test]
fn verify_owner_surfaces_a_reader_failure() {
    let dir = tempfile::tempdir().expect("tempdir");
    with_secret(dir.path(), "s3cret");
    assert!(matches!(
        verify_owner(SensitivityTier::Secret, dir.path(), |_| Err(io::Error::other("eof"))),
        Err(OwnerAuthError::Io(_))
    ));
}
