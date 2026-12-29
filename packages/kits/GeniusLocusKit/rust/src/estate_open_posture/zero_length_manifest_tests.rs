// codechi:test zut
use crate::estate_catalog::EstateRecord;
use super::EstateOpenPosture;
use super::EstateOpenPostureKeyOrigin;
use super::test_support::*;

#[test]
fn zero_length_manifest_is_no_declaration_and_the_first_key_is_minted() {
    let dir = scratch("zero-length-manifest");
    let record = EstateRecord::new("zero-length-manifest", &dir);
    std::fs::write(record.manifest_path(), b"").unwrap();
    assert_eq!(EstateOpenPosture::manifest_encryption_of(&record), Ok(None));
    let (key, origin) = EstateOpenPosture::provide_new_estate_key(&record.database_path(), true, None, Some(&scratch_backup(&dir))).unwrap();
    assert_eq!((key.len(), origin), (32, EstateOpenPostureKeyOrigin::Minted));
}

#[cfg(unix)]
#[test]
fn symlinked_zero_length_manifest_is_refused() {
    let dir = scratch("zero-length-manifest-link");
    let record = EstateRecord::new("zero-length-manifest-link", &dir);
    let target = dir.join("empty.json");
    std::fs::write(&target, b"").unwrap();
    std::os::unix::fs::symlink(&target, record.manifest_path()).unwrap();
    let answer = EstateOpenPosture::manifest_encryption_of(&record);
    assert!(matches!(answer, Err(super::EstateOpenPostureError::ManifestRefused(_))), "{answer:?}");
}
