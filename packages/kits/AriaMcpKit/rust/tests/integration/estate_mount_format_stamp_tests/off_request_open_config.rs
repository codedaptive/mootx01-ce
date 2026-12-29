//! SQLite opens honor the requested Off or keyed encryption configuration.

use aria_mcp::dream_runner::{run_one_dreaming_cycle_with_after_open, DreamRunError};
use aria_mcp::estate_registry::{EstateOpening, EstateRegistry};
use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::EstateManifestEncryption;
use persistence_kit::EstateEncryptionConfig;

use crate::scratch::ScratchDir;
use super::support::*;
use super::support_opens::*;

/// An Off mount refuses ciphertext without changing the estate, key, or manifest.
#[test]
fn mount_off_refuses_keyed_estate() {
    if crate::reexec::run_in_child() { return; }
    let scratch = ScratchDir::new("mount-off-keyed");
    setup(&scratch);
    let record = record_in(&scratch, "keyed");
    let path = path_text(&record);
    encrypted_estate_at(&record, EstateFormatVersion::CURRENT);
    let file_before = std::fs::read(&path).expect("estate reads");
    let key_before = key_bytes(&record);
    let manifest_before = record.manifest_path().exists().then(|| manifest_bytes(&record));
    let registry = EstateRegistry::new_inmemory_bare();
    let refused = expect_mount_request_refusal(&registry, &record, mount_request_with(&record, EstateEncryptionConfig::off()));
    assert!(refused.starts_with(&posture_refusal(&path, "")), "unexpected refusal: {refused}");
    assert_eq!(std::fs::read(&path).expect("estate reads"), file_before);
    assert_eq!(key_bytes(&record), key_before);
    assert_eq!(record.manifest_path().exists().then(|| manifest_bytes(&record)), manifest_before);
}

/// An Off serve open refuses ciphertext without changing the estate, key, or manifest.
#[test]
fn serve_off_refuses_keyed_estate() {
    if crate::reexec::run_in_child() { return; }
    let scratch = ScratchDir::new("serve-off-keyed");
    setup(&scratch);
    let record = record_in(&scratch, "keyed");
    let path = path_text(&record);
    encrypted_estate_at(&record, EstateFormatVersion::CURRENT);
    let file_before = std::fs::read(&path).expect("estate reads");
    let key_before = key_bytes(&record);
    let manifest_before = record.manifest_path().exists().then(|| manifest_bytes(&record));
    let refused = expect_serve_estate_refusal(&record, mount_request_with(&record, EstateEncryptionConfig::off()));
    assert!(refused.starts_with(&posture_refusal(&path, "")), "unexpected refusal: {refused}");
    assert_eq!(std::fs::read(&path).expect("estate reads"), file_before);
    assert_eq!(key_bytes(&record), key_before);
    assert_eq!(record.manifest_path().exists().then(|| manifest_bytes(&record)), manifest_before);
}

/// An Off mount creates a stamped plaintext estate despite a sibling key.
#[test]
fn mount_off_creates_plaintext_with_key_beside_it() {
    if crate::reexec::run_in_child() { return; }
    let scratch = ScratchDir::new("mount-off-absent");
    setup(&scratch);
    let record = record_in(&scratch, "absent");
    absent_estate_with_key(&record);
    let key_before = key_bytes(&record);
    let registry = EstateRegistry::new_inmemory_bare();
    let mount = expect_mount_request(&registry, &record, mount_request_with(&record, EstateEncryptionConfig::off()));
    close_mount(&registry, &mount);
    let path = path_text(&record);
    assert_plaintext_file(&path);
    assert_eq!(key_bytes(&record), key_before);
    assert_eq!(stamp_of(&path), Some(EstateFormatVersion::CURRENT));
    assert!(!record.manifest_path().exists());
}

/// An Off serve open creates a stamped plaintext estate despite a sibling key.
#[test]
fn serve_off_creates_plaintext_with_key_beside_it() {
    if crate::reexec::run_in_child() { return; }
    let scratch = ScratchDir::new("serve-off-absent");
    setup(&scratch);
    let record = record_in(&scratch, "absent");
    absent_estate_with_key(&record);
    let key_before = key_bytes(&record);
    let config = expect_serve_estate(&record, mount_request_with(&record, EstateEncryptionConfig::off()));
    drop(config);
    let path = path_text(&record);
    assert_plaintext_file(&path);
    assert_eq!(key_bytes(&record), key_before);
    assert_eq!(stamp_of(&path), Some(EstateFormatVersion::CURRENT));
    assert_eq!(manifest_encryption(&record), EstateManifestEncryption::Off);
}

/// A keyed serve open opens existing ciphertext, keeps its key and writes no `estate.json`.
#[test]
fn serve_keyed_opens_keyed_estate() {
    if crate::reexec::run_in_child() { return; }
    let scratch = ScratchDir::new("serve-keyed-keyed");
    setup(&scratch);
    let record = record_in(&scratch, "keyed");
    encrypted_estate_at(&record, EstateFormatVersion::CURRENT);
    let key_before = key_bytes(&record);
    let config = expect_serve_estate(&record, mount_request_with(&record, EstateEncryptionConfig::full_database_with_key(key_before.clone())));
    drop(config);
    assert_encrypted_file(&path_text(&record));
    assert_eq!(key_bytes(&record), key_before);
    assert!(!record.manifest_path().exists(), "a serve open of an existing estate writes no estate.json");
}

/// An Off dream refuses ciphertext without running after-open or changing the files.
#[test]
fn dream_off_refuses_keyed_estate() {
    if crate::reexec::run_in_child() { return; }
    let scratch = ScratchDir::new("dream-off-keyed");
    setup(&scratch);
    let record = record_in(&scratch, "keyed");
    let path = path_text(&record);
    encrypted_estate_at(&record, EstateFormatVersion::CURRENT);
    let file_before = std::fs::read(&path).expect("estate reads");
    let key_before = key_bytes(&record);
    let manifest_before = record.manifest_path().exists().then(|| manifest_bytes(&record));
    let mut after_open_ran = false;
    let result = run_one_dreaming_cycle_with_after_open(&path, OWNER, EstateOpening::TRANSIENT,
        EstateEncryptionConfig::off(), 1_700_000_000.0, "dream-off-session", || { after_open_ran = true; Ok(()) });
    match result {
        Err(DreamRunError::EstateOpen(text)) => {
            assert_eq!(text, posture_refusal(&path, "the request declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). A mount does not change the posture: if the file is encrypted, request the encrypted posture."));
        }
        other => panic!("expected an estate open refusal, got {other:?}"),
    }
    assert!(!after_open_ran);
    assert_eq!(std::fs::read(&path).expect("estate reads"), file_before);
    assert_eq!(key_bytes(&record), key_before);
    assert_eq!(record.manifest_path().exists().then(|| manifest_bytes(&record)), manifest_before);
}

/// A keyed dream refuses a wrong key, then opens with the correct key.
#[test]
fn dream_keyed_opens_keyed_estate() {
    if crate::reexec::run_in_child() { return; }
    let scratch = ScratchDir::new("dream-keyed-keyed");
    setup(&scratch);
    let record = record_in(&scratch, "keyed");
    let path = path_text(&record);
    encrypted_estate_at(&record, EstateFormatVersion::CURRENT);
    let key_before = key_bytes(&record);
    let file_before = std::fs::read(&path).expect("estate reads");
    let wrong_key = key_before.iter().map(|byte| !byte).collect();
    let mut after_open_ran = false;
    let result = run_one_dreaming_cycle_with_after_open(&path, OWNER, EstateOpening::TRANSIENT,
        EstateEncryptionConfig::full_database_with_key(wrong_key), 1_700_000_000.0,
        "dream-wrong-key-session", || { after_open_ran = true; Ok(()) });
    assert!(matches!(&result, Err(DreamRunError::EstateOpen(_))), "wrong key must refuse the dream open: {result:?}");
    assert!(!after_open_ran);
    assert_eq!(std::fs::read(&path).expect("estate reads"), file_before);
    assert_eq!(key_bytes(&record), key_before);
    let mut after_open_ran = false;
    let result = run_one_dreaming_cycle_with_after_open(&path, OWNER, EstateOpening::TRANSIENT,
        EstateEncryptionConfig::full_database_with_key(key_before.clone()), 1_700_000_000.0,
        "dream-keyed-session", || { after_open_ran = true; Ok(()) });
    assert!(result.is_ok(), "keyed dream must succeed: {result:?}");
    assert!(after_open_ran);
    assert_encrypted_file(&path);
    assert_eq!(key_bytes(&record), key_before);
}
