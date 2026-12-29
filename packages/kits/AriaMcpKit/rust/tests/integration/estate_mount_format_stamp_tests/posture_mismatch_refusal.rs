//! A plaintext request on an encrypted estate and an encrypted request on a plaintext
//! estate are refused by the mount and the serve open, with `estate.json` unchanged.

use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::EstateManifestEncryption;
use persistence_kit::EstateEncryptionConfig;

use crate::scratch::ScratchDir;

use super::support::*;
use super::support_opens::*;

/// The name of the manifest file beside the estate.
const MANIFEST_FILE: &str = "estate.json";

/// A plaintext mount of an encrypted estate is refused with the plaintext posture
/// reason. The estate is at the current stamp, so the refusal comes from the posture
/// check and not from the stamp check. The directory is left as it was after the encrypted
/// mount, the seeded `estate.json` included.
#[test]
fn mount_refuses_a_plaintext_request_on_an_encrypted_estate_and_leaves_estate_json_unchanged() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("mount-plaintext-on-encrypted");
    setup(&scratch);
    let record = record_in(&scratch, "encrypted");
    let path = path_text(&record);
    encrypted_estate_at(&record, EstateFormatVersion::CURRENT);
    earlier_manifest_at(&record, EstateManifestEncryption::Encrypted);

    let registry = EstateRegistry::new_inmemory_bare();
    let mount = expect_mount_request(
        &registry,
        &record,
        mount_request_with(&record, EstateEncryptionConfig::full_database_with_key(key_bytes(&record))),
    );
    close_mount(&registry, &mount);
    assert_eq!(
        manifest_encryption(&record),
        EstateManifestEncryption::Encrypted,
        "precondition: the seeded estate.json still declares encryption after the encrypted mount"
    );
    let manifest_before = manifest_bytes(&record);
    let before = snapshot(&record.directory);
    assert!(before.contains_key(MANIFEST_FILE), "precondition: estate.json is part of the compared directory");

    let refused = expect_mount_request_refusal(&registry, &record, mount_request(&record));
    assert_eq!(
        refused,
        posture_refusal(&path, REASON_PLAINTEXT_REQUEST_ON_NON_PLAINTEXT),
        "the plaintext mount refuses the encrypted estate with the plaintext posture reason"
    );
    assert_untouched(&record.directory, &before);
    assert_eq!(manifest_bytes(&record), manifest_before, "the refused mount leaves the bytes of estate.json unchanged");
}

/// A plaintext serve open of an encrypted estate is refused with the plaintext posture
/// reason. The directory is left as it was after the encrypted serve open, the seeded
/// `estate.json` included.
#[test]
fn serve_open_refuses_a_plaintext_request_on_an_encrypted_estate_and_leaves_estate_json_unchanged() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("serve-plaintext-on-encrypted");
    setup(&scratch);
    let record = record_in(&scratch, "encrypted");
    let path = path_text(&record);
    encrypted_estate_at(&record, EstateFormatVersion::CURRENT);
    earlier_manifest_at(&record, EstateManifestEncryption::Encrypted);
    let config = expect_serve_estate(&record, mount_request_with(&record, EstateEncryptionConfig::full_database_with_key(key_bytes(&record))));
    drop(config);
    assert_eq!(
        manifest_encryption(&record),
        EstateManifestEncryption::Encrypted,
        "precondition: the seeded estate.json still declares encryption after the encrypted serve open"
    );
    let manifest_before = manifest_bytes(&record);
    let before = snapshot(&record.directory);
    assert!(before.contains_key(MANIFEST_FILE), "precondition: estate.json is part of the compared directory");

    let refused = expect_serve_estate_refusal(&record, mount_request(&record));
    assert_eq!(
        refused,
        posture_refusal(&path, REASON_PLAINTEXT_REQUEST_ON_NON_PLAINTEXT),
        "the plaintext serve open refuses the encrypted estate with the plaintext posture reason"
    );
    assert_untouched(&record.directory, &before);
    assert_eq!(manifest_bytes(&record), manifest_before, "the refused serve open leaves the bytes of estate.json unchanged");
}

/// An encrypted mount of a plaintext estate is refused with the encrypted posture
/// reason. The directory is left as it was after the plaintext mount, the seeded
/// `estate.json` included.
#[test]
fn mount_refuses_an_encrypted_request_on_a_plaintext_estate_and_leaves_estate_json_unchanged() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("mount-encrypted-on-plaintext");
    setup(&scratch);
    let record = record_in(&scratch, "plaintext");
    let path = path_text(&record);
    plaintext_estate_at(&record, EstateFormatVersion::CURRENT);
    earlier_manifest_at(&record, EstateManifestEncryption::Plaintext);

    let registry = EstateRegistry::new_inmemory_bare();
    let mount = expect_mount(&registry, &record);
    close_mount(&registry, &mount);
    assert_eq!(
        manifest_encryption(&record),
        EstateManifestEncryption::Plaintext,
        "precondition: the seeded estate.json still declares plaintext after the plaintext mount"
    );
    let manifest_before = manifest_bytes(&record);
    let before = snapshot(&record.directory);
    assert!(before.contains_key(MANIFEST_FILE), "precondition: estate.json is part of the compared directory");

    let refused = expect_mount_request_refusal(
        &registry,
        &record,
        mount_request_with(&record, EstateEncryptionConfig::full_database()),
    );
    assert_eq!(
        refused,
        posture_refusal(&path, REASON_ENCRYPTED_REQUEST_ON_PLAINTEXT),
        "the encrypted mount refuses the plaintext estate with the encrypted posture reason"
    );
    assert_untouched(&record.directory, &before);
    assert_eq!(manifest_bytes(&record), manifest_before, "the refused mount leaves the bytes of estate.json unchanged");
}

/// An encrypted serve open of a plaintext estate is refused with the encrypted posture
/// reason. The directory is left as it was after the plaintext serve open, the seeded
/// `estate.json` included.
#[test]
fn serve_open_refuses_an_encrypted_request_on_a_plaintext_estate_and_leaves_estate_json_unchanged() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("serve-encrypted-on-plaintext");
    setup(&scratch);
    let record = record_in(&scratch, "plaintext");
    let path = path_text(&record);
    plaintext_estate_at(&record, EstateFormatVersion::CURRENT);
    earlier_manifest_at(&record, EstateManifestEncryption::Plaintext);
    let config = expect_serve_estate(&record, mount_request(&record));
    drop(config);
    assert_eq!(
        manifest_encryption(&record),
        EstateManifestEncryption::Plaintext,
        "precondition: the seeded estate.json still declares plaintext after the plaintext serve open"
    );
    let manifest_before = manifest_bytes(&record);
    let before = snapshot(&record.directory);
    assert!(before.contains_key(MANIFEST_FILE), "precondition: estate.json is part of the compared directory");

    let refused = expect_serve_estate_refusal(&record, mount_request_with(&record, EstateEncryptionConfig::full_database()));
    assert_eq!(
        refused,
        posture_refusal(&path, REASON_ENCRYPTED_REQUEST_ON_PLAINTEXT),
        "the encrypted serve open refuses the plaintext estate with the encrypted posture reason"
    );
    assert_untouched(&record.directory, &before);
    assert_eq!(manifest_bytes(&record), manifest_before, "the refused serve open leaves the bytes of estate.json unchanged");
}
