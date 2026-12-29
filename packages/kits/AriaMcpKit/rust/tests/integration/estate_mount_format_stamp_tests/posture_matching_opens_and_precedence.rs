use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::estate_format::EstateFormatVersion;
use persistence_kit::{EstateEncryptionConfig, InstallKeyBackup};

use crate::scratch::ScratchDir;

use super::backup_for::backup_for;
use super::backup_record_count::backup_record_count;
use super::mount_request_backed::mount_request_backed;
use super::support::*;
use super::support_opens::*;

/// A plaintext mount of an existing plaintext estate with no `estate.json` opens it, keeps
/// its stamp and writes no `estate.json`.
#[test]
fn mount_opens_a_matching_plaintext_request_on_an_existing_estate_and_writes_no_estate_json() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("mount-plaintext-match");
    setup(&scratch);
    let record = record_in(&scratch, "plaintext");
    let path = path_text(&record);
    std::fs::create_dir_all(&record.directory).expect("the estate directory is created");
    current_estate(&path);
    assert_plaintext_file(&path);
    assert!(!record.manifest_path().exists(), "precondition: no estate.json before the mount");

    let registry = EstateRegistry::new_inmemory_bare();
    let mount = expect_mount(&registry, &record);
    close_mount(&registry, &mount);
    assert!(!record.manifest_path().exists(), "a mount of an existing estate writes no estate.json");
    assert_eq!(stamp_of(&path), Some(EstateFormatVersion::CURRENT), "a current plaintext estate keeps its stamp");
}

#[test]
fn mount_opens_an_encrypted_request_on_an_absent_estate_when_the_install_key_sits_beside_it() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("mount-keyed-absent");
    setup(&scratch);
    let record = record_in(&scratch, "keyed");
    let path = path_text(&record);
    std::fs::create_dir_all(&record.directory).expect("the estate directory is created");
    persistence_kit::ensure_install_key(&record.directory, &backup_for(&record)).expect("the install key is written beside the estate");
    assert!(!record.database_path().exists(), "precondition: the estate file is absent");
    let open_backup = scratch.join("open-backup");
    assert_eq!(backup_record_count(&open_backup), 0, "precondition: the opening's backup holds no record");

    let registry = EstateRegistry::new_inmemory_bare();
    let mount = expect_mount_request(
        &registry,
        &record,
        mount_request_backed(&record, EstateEncryptionConfig::full_database_with_key(key_bytes(&record)), InstallKeyBackup::Directory(open_backup.clone())),
    );
    close_mount(&registry, &mount);
    assert_eq!(backup_record_count(&open_backup), 0, "a configured key is used as given; the open loads no key through the opening's backup");
    assert!(record.database_path().is_file(), "the mount creates the estate file");
    assert_encrypted_file(&path);
    assert_eq!(stamp_of(&path), Some(EstateFormatVersion::CURRENT), "the new keyed estate is stamped current");
    assert!(!record.manifest_path().exists());
}

/// A plaintext request on an encrypted estate stamped 1.17 is refused with the posture
/// reason, not the stamp refusal: the posture check runs first. The directory is left as
/// it was.
#[test]
fn posture_refusal_wins_over_an_older_stamp_on_an_encrypted_estate() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("posture-wins-encrypted");
    setup(&scratch);
    let record = record_in(&scratch, "encrypted-older");
    let path = path_text(&record);
    encrypted_estate_at(&record, EstateFormatVersion::V1_17);
    let before = snapshot(&record.directory);

    let registry = EstateRegistry::new_inmemory_bare();
    let refused = expect_mount_request_refusal(&registry, &record, mount_request(&record));
    assert_eq!(
        refused,
        posture_refusal(&path, REASON_PLAINTEXT_REQUEST_ON_NON_PLAINTEXT),
        "the posture reason is returned, not the stamp refusal"
    );
    assert_untouched(&record.directory, &before);
    assert_no_wal(&record.directory);
}

/// An encrypted request on a plaintext estate stamped 1.17 is refused with the posture
/// reason, not the stamp refusal: the posture check runs first. The directory is left as
/// it was.
#[test]
fn posture_refusal_wins_over_an_older_stamp_on_a_plaintext_estate() {
    if crate::reexec::run_in_child() {
        return;
    }
    let scratch = ScratchDir::new("posture-wins-plaintext");
    setup(&scratch);
    let record = record_in(&scratch, "plaintext-older");
    let path = path_text(&record);
    plaintext_estate_at(&record, EstateFormatVersion::V1_17);
    let before = snapshot(&record.directory);

    let registry = EstateRegistry::new_inmemory_bare();
    let refused = expect_mount_request_refusal(
        &registry,
        &record,
        mount_request_with(&record, EstateEncryptionConfig::full_database()),
    );
    assert_eq!(
        refused,
        posture_refusal(&path, REASON_ENCRYPTED_REQUEST_ON_PLAINTEXT),
        "the posture reason is returned, not the stamp refusal"
    );
    assert_untouched(&record.directory, &before);
}
