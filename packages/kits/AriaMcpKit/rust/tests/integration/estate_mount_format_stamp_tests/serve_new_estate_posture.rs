//! The serve open creates a new estate on an absent path with the posture the install
//! key allows: keyed when a key sits beside it, plaintext when none does.

use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::EstateManifestEncryption;
use persistence_kit::{EstateEncryptionConfig, InstallKeyBackup};

use crate::scratch::ScratchDir;

use super::backup_record_count::backup_record_count;
use super::mount_request_backed::mount_request_backed;
use super::support::*;
use super::support_opens::*;

/// An encrypted serve open of an absent estate with an install key beside it opens a new
/// keyed estate: the serve twin of
/// `mount_opens_an_encrypted_request_on_an_absent_estate_when_the_install_key_sits_beside_it`
/// in `posture_matching_opens_and_precedence.rs`.
/// The file is ciphertext, stamped current, and `estate.json` records the encrypted posture.
#[test]
fn serve_open_opens_an_encrypted_request_on_an_absent_estate_when_the_install_key_sits_beside_it() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("serve-keyed-absent");
    setup(&scratch);
    let record = record_in(&scratch, "keyed");
    absent_estate_with_key(&record);
    let key_before = key_bytes(&record);
    let open_backup = scratch.join("open-backup");
    assert_eq!(backup_record_count(&open_backup), 0, "precondition: the opening's backup holds no record");

    let config = expect_serve_estate(
        &record,
        mount_request_backed(&record, EstateEncryptionConfig::full_database_with_key(key_before.clone()), InstallKeyBackup::Directory(open_backup.clone())),
    );
    drop(config);
    assert_eq!(backup_record_count(&open_backup), 0, "a configured key is used as given; the open loads no key through the opening's backup");
    assert!(record.database_path().is_file(), "the serve open creates the estate file");
    // A dropped serve config does not close the queue database synchronously, so a `-wal` beside it is not evidence of an unclean close.
    let path = path_text(&record);
    assert_eq!(
        stamp_of(&path),
        Some(EstateFormatVersion::CURRENT),
        "an open of a current encrypted estate keeps its stamp, read back through the adopted key"
    );
    assert_encrypted_file(&path);
    assert_eq!(
        std::fs::read(record.directory.join(persistence_kit::INSTALL_KEY_FILE)).expect("db.key reads"),
        key_before,
        "an open never rewrites the key beside the estate"
    );
    assert_eq!(
        manifest_encryption(&record),
        EstateManifestEncryption::Encrypted,
        "the serve open records the encrypted posture it was given"
    );
}

/// A plaintext serve open of an absent estate with no install key beside it creates a
/// plaintext estate, stamped current, with no `db.key`, and `estate.json` records the
/// plaintext posture. The serve twin of the absent-mount case in
/// `mount_opens_a_current_estate_and_creates_an_absent_one_with_the_default_encoder`
/// in `current_and_new_estate_opens.rs`.
#[test]
fn serve_open_creates_a_plaintext_estate_on_an_absent_path_with_no_install_key() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("serve-plaintext-absent");
    setup(&scratch);
    let record = record_in(&scratch, "absent");
    let path = path_text(&record);
    assert!(!record.directory.exists(), "precondition: the estate directory is absent");

    let config = expect_serve_estate(&record, mount_request(&record));
    drop(config);
    assert!(record.database_path().is_file(), "the serve open creates the estate file");
    assert_plaintext_file(&path);
    assert!(!key_beside(&record.directory), "a plaintext serve open of an absent estate creates no db.key");
    assert_eq!(stamp_of(&path), Some(EstateFormatVersion::CURRENT), "the new plaintext estate is stamped current");
    assert_eq!(
        manifest_encryption(&record),
        EstateManifestEncryption::Plaintext,
        "the serve open records the plaintext posture it was given"
    );
}
