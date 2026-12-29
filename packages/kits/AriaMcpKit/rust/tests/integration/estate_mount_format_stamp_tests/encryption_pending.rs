//! The encryption-pending state, a plaintext estate with `db.key` beside it: mount and
//! serve open it under either request, and leave the key and `estate.json` unchanged.

use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::{EstateManifestEncryption, EstateRecord};
use persistence_kit::EstateEncryptionConfig;

use crate::scratch::ScratchDir;

use super::backup_for::backup_for;
use super::support::*;
use super::support_opens::*;

/// The encryption-pending state (R-32, S-208): a plaintext estate at the current stamp with
/// an install key (`db.key`) beside it. The key is written after the plaintext estate, because
/// a new estate file is keyed whenever an install key sits beside it: a key written first would
/// make the maintenance open in `plaintext_estate_at` create an encrypted file. Before returning
/// it checks that the key sits beside the estate and that the pending predicate answers true for
/// the record.
fn pending_estate_at(record: &EstateRecord) {
    plaintext_estate_at(record, EstateFormatVersion::CURRENT);
    persistence_kit::ensure_install_key(&record.directory, &backup_for(record)).expect("the install key is written beside the estate");
    assert!(key_beside(&record.directory), "precondition: db.key sits beside the plaintext estate");
    assert_eq!(
        genius_locus_kit::EstateOpenPosture::encryption_pending(record),
        Ok(true),
        "precondition: a plaintext estate with db.key beside it is encryption pending"
    );
}

/// Asserts what a successful open of a pending estate leaves behind: the file still begins
/// with the plaintext header and reads at the current stamp, the key bytes are those from
/// before the open, and `estate.json` holds the bytes from before the open, or is still
/// absent when `manifest_before` is `None`. The checks are per file, not a snapshot of the
/// directory, because a dropped serve config does not close the queue database
/// synchronously.
fn assert_pending_open_left_files_alone(record: &EstateRecord, key_before: &[u8], manifest_before: Option<&[u8]>) {
    let path = path_text(record);
    assert_plaintext_file(&path);
    assert_eq!(stamp_of(&path), Some(EstateFormatVersion::CURRENT), "the pending estate keeps its stamp");
    assert_eq!(key_bytes(record).as_slice(), key_before, "an open never rewrites the key beside the estate");
    match manifest_before {
        Some(before) => assert_eq!(
            manifest_bytes(record).as_slice(),
            before,
            "an open of a pending estate leaves the bytes of estate.json unchanged"
        ),
        None => assert!(!record.manifest_path().exists(), "an open of a pending estate writes no estate.json"),
    }
}

/// An encrypted mount of a pending estate opens it (R-32, S-208). The file stays plaintext,
/// and the key and `estate.json`, which declares Encrypted, keep their bytes.
#[test]
fn mount_opens_an_encrypted_request_on_a_pending_plaintext_estate_and_leaves_estate_json_unchanged() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("mount-encrypted-pending-declared-encrypted");
    setup(&scratch);
    let record = record_in(&scratch, "pending");
    pending_estate_at(&record);
    earlier_manifest_at(&record, EstateManifestEncryption::Encrypted);
    let key_before = key_bytes(&record);
    let manifest_before = manifest_bytes(&record);

    let registry = EstateRegistry::new_inmemory_bare();
    let mount = expect_mount_request(
        &registry,
        &record,
        mount_request_with(&record, EstateEncryptionConfig::full_database_with_key(key_bytes(&record))),
    );
    close_mount(&registry, &mount);
    assert_pending_open_left_files_alone(&record, &key_before, Some(manifest_before.as_slice()));
}

/// An encrypted serve open of a pending estate opens it, with the same results as the mount
/// (R-32, S-208).
#[test]
fn serve_open_opens_an_encrypted_request_on_a_pending_plaintext_estate_and_leaves_estate_json_unchanged() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("serve-encrypted-pending-declared-encrypted");
    setup(&scratch);
    let record = record_in(&scratch, "pending");
    pending_estate_at(&record);
    earlier_manifest_at(&record, EstateManifestEncryption::Encrypted);
    let key_before = key_bytes(&record);
    let manifest_before = manifest_bytes(&record);

    let config = expect_serve_estate(&record, mount_request_with(&record, EstateEncryptionConfig::full_database_with_key(key_bytes(&record))));
    drop(config);
    assert_pending_open_left_files_alone(&record, &key_before, Some(manifest_before.as_slice()));
}

/// A plaintext mount of a pending estate that declares Encrypted opens it (R-32, S-208). The
/// request does not change the declaration: `estate.json` keeps its bytes and still declares
/// Encrypted.
#[test]
fn mount_opens_a_plaintext_request_on_a_pending_estate_declared_encrypted_and_leaves_estate_json_unchanged() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("mount-plaintext-pending-declared-encrypted");
    setup(&scratch);
    let record = record_in(&scratch, "pending");
    pending_estate_at(&record);
    earlier_manifest_at(&record, EstateManifestEncryption::Encrypted);
    let key_before = key_bytes(&record);
    let manifest_before = manifest_bytes(&record);

    let registry = EstateRegistry::new_inmemory_bare();
    let mount = expect_mount(&registry, &record);
    close_mount(&registry, &mount);
    assert_pending_open_left_files_alone(&record, &key_before, Some(manifest_before.as_slice()));
}

/// A plaintext serve open of a pending estate that declares Encrypted opens it, and the
/// declaration keeps its bytes (R-32, S-208). This is the request shape the apps send.
#[test]
fn serve_open_opens_a_plaintext_request_on_a_pending_estate_declared_encrypted_and_leaves_estate_json_unchanged() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("serve-plaintext-pending-declared-encrypted");
    setup(&scratch);
    let record = record_in(&scratch, "pending");
    pending_estate_at(&record);
    earlier_manifest_at(&record, EstateManifestEncryption::Encrypted);
    let key_before = key_bytes(&record);
    let manifest_before = manifest_bytes(&record);

    let config = expect_serve_estate(&record, mount_request(&record));
    drop(config);
    assert_pending_open_left_files_alone(&record, &key_before, Some(manifest_before.as_slice()));
}

/// An encrypted mount of a pending estate that declares Plaintext opens it, and the
/// declaration keeps its bytes (R-32, S-208, S-172 part 1: a Plaintext declaration is the
/// owner's choice, and the request does not make it).
#[test]
fn mount_opens_an_encrypted_request_on_a_pending_estate_declared_plaintext_and_leaves_estate_json_unchanged() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("mount-encrypted-pending-declared-plaintext");
    setup(&scratch);
    let record = record_in(&scratch, "pending");
    pending_estate_at(&record);
    earlier_manifest_at(&record, EstateManifestEncryption::Plaintext);
    let key_before = key_bytes(&record);
    let manifest_before = manifest_bytes(&record);

    let registry = EstateRegistry::new_inmemory_bare();
    let mount = expect_mount_request(
        &registry,
        &record,
        mount_request_with(&record, EstateEncryptionConfig::full_database_with_key(key_bytes(&record))),
    );
    close_mount(&registry, &mount);
    assert_pending_open_left_files_alone(&record, &key_before, Some(manifest_before.as_slice()));
}

/// An encrypted serve open of a pending estate that declares Plaintext opens it, and the
/// declaration keeps its bytes (R-32, S-208).
#[test]
fn serve_open_opens_an_encrypted_request_on_a_pending_estate_declared_plaintext_and_leaves_estate_json_unchanged() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("serve-encrypted-pending-declared-plaintext");
    setup(&scratch);
    let record = record_in(&scratch, "pending");
    pending_estate_at(&record);
    earlier_manifest_at(&record, EstateManifestEncryption::Plaintext);
    let key_before = key_bytes(&record);
    let manifest_before = manifest_bytes(&record);

    let config = expect_serve_estate(&record, mount_request_with(&record, EstateEncryptionConfig::full_database_with_key(key_bytes(&record))));
    drop(config);
    assert_pending_open_left_files_alone(&record, &key_before, Some(manifest_before.as_slice()));
}

/// A plaintext mount of a pending estate with no `estate.json` opens it and writes none
/// (R-32, S-208). No declaration is written: a Plaintext declaration is an owner's choice,
/// and this open is not one.
#[test]
fn mount_opens_a_plaintext_request_on_a_pending_estate_with_no_estate_json_and_writes_none() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("mount-plaintext-pending-no-manifest");
    setup(&scratch);
    let record = record_in(&scratch, "pending");
    pending_estate_at(&record);
    assert!(!record.manifest_path().exists(), "precondition: no estate.json before the open");
    let key_before = key_bytes(&record);

    let registry = EstateRegistry::new_inmemory_bare();
    let mount = expect_mount(&registry, &record);
    close_mount(&registry, &mount);
    assert_pending_open_left_files_alone(&record, &key_before, None);
}

/// A plaintext serve open of a pending estate with no `estate.json` opens it and writes none
/// (R-32, S-208). The serve twin of the mount test above.
#[test]
fn serve_open_opens_a_plaintext_request_on_a_pending_estate_with_no_estate_json_and_writes_none() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("serve-plaintext-pending-no-manifest");
    setup(&scratch);
    let record = record_in(&scratch, "pending");
    pending_estate_at(&record);
    assert!(!record.manifest_path().exists(), "precondition: no estate.json before the open");
    let key_before = key_bytes(&record);

    let config = expect_serve_estate(&record, mount_request(&record));
    drop(config);
    assert_pending_open_left_files_alone(&record, &key_before, None);
}
