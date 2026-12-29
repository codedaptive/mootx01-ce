// codechi:test rit
// Tests of the backup record path derived from a non-UTF-8 backup folder.

use std::path::Path;
use std::path::PathBuf;

use persistence_kit::INSTALL_KEY_FILE;
use persistence_kit::InstallKeyBackup;
use persistence_kit::create_install_key;
use persistence_kit::estate_migration::EstateFileState;
use persistence_kit::estate_migration::MigrationError;
use persistence_kit::estate_migration::detect_estate_file_state;
use persistence_kit::load_install_key;

use crate::estate_catalog::EstateManifestEncryption;
use crate::estate_catalog::EstateRecord;
use super::EstateOpenPosture;
use super::EstateOpenPostureError;
use super::refusal_test_support::*;
use super::test_support::*;

/// The record path the damaged-backup guard inspects is derived without
/// loss. For a backup folder whose path is not UTF-8, `load_install_key`
/// names the record only as lossy display text, and the path rebuilt from
/// that text is another entry. `unrecoverable_record_path` returns the
/// record inside the very `PathBuf` the backup was created with, under the
/// record name `load_install_key` uses for this directory. Text that names a
/// record in another folder derives nothing. Nothing is created: a missing
/// backup folder holds no record.
#[cfg(unix)]
#[test]
fn the_unrecoverable_record_path_is_derived_without_loss_from_the_backup_folder() {
    use std::os::unix::ffi::OsStrExt as _;
    let dir = scratch("record-path-lossless");
    let folder = non_utf8_backup_folder(&dir);
    let backup = InstallKeyBackup::Directory(folder.clone());
    let location = match load_install_key(&dir, &backup) {
        Err(MigrationError::InstallKeyUnrecoverable { backup, .. }) => backup,
        other => panic!("premise: no key and no backup record, got {other:?}"),
    };
    assert!(location.contains('\u{FFFD}'), "premise: the error names the record as lossy text: {location}");
    // The record name depends only on the key directory, so a UTF-8 twin
    // folder shows it without loss.
    let twin = dir.join("key-backup-twin");
    let record_name = match load_install_key(&dir, &InstallKeyBackup::Directory(twin.clone())) {
        Err(MigrationError::InstallKeyUnrecoverable { backup, .. }) => PathBuf::from(backup)
            .strip_prefix(&twin).expect("the twin's record is inside the twin folder").to_path_buf(),
        other => panic!("premise: no key and no backup record, got {other:?}"),
    };
    let expected = folder.join(&record_name);
    assert_ne!(PathBuf::from(&location), expected, "premise: the path rebuilt from the text is another entry");

    let derived = EstateOpenPosture::unrecoverable_record_path(&backup, &location)
        .expect("the record path is derived from the backup folder");
    assert_eq!(derived, expected, "the derived path is the record load_install_key named");
    assert_eq!(derived.parent().expect("the record has a folder").as_os_str().as_bytes(), folder.as_os_str().as_bytes(),
               "the record sits in the PathBuf the backup was created with, byte for byte");
    let elsewhere = twin.join(&record_name).display().to_string();
    assert_eq!(EstateOpenPosture::unrecoverable_record_path(&backup, &elsewhere), None,
               "a record named in another folder is not this backup's");
    assert!(std::fs::symlink_metadata(&folder).is_err(), "nothing was created");
    assert!(std::fs::symlink_metadata(&twin).is_err(), "nothing was created");
}

/// A damaged backup record in a folder whose path is not UTF-8 is still
/// found, so an encrypted declaration keeps `InstallKeyExists` instead of
/// being misreported as `EncryptedManifestWithoutKey`. Both forms run; the
/// record form gets the backup through the record-form seam. This needs a
/// filesystem that stores such a name. APFS refuses it with `EILSEQ`, so on
/// macOS this test ends at that probe, and
/// `the_unrecoverable_record_path_is_derived_without_loss_from_the_backup_folder`
/// is the gate there.
#[cfg(any(target_os = "macos", target_os = "linux"))]
#[test]
fn a_damaged_record_in_a_non_utf8_backup_folder_keeps_install_key_exists() {
    let dir = scratch("damaged-record-non-utf8");
    let folder = non_utf8_backup_folder(&dir);
    match std::fs::create_dir(&folder) {
        Ok(()) => std::fs::remove_dir(&folder).unwrap(),
        Err(e) if e.raw_os_error() == Some(EILSEQ) => {
            eprintln!("this filesystem refuses a name that is not UTF-8 (EILSEQ): {e}");
            return;
        }
        Err(e) => panic!("cannot probe a non-UTF-8 folder name: {e}"),
    }
    let db = dir.join("estate.sqlite");
    let backup = InstallKeyBackup::Directory(folder.clone());
    create_install_key(&dir, &backup).unwrap();
    std::fs::remove_file(dir.join(INSTALL_KEY_FILE)).unwrap();
    let backup_record = std::fs::read_dir(&folder).unwrap().next().unwrap().unwrap().path();
    let damaged_bytes = b"not a usable key backup record";
    std::fs::write(&backup_record, damaged_bytes).unwrap();
    let record = EstateRecord::new("damaged-non-utf8-estate", &dir);
    let manifest = write_estate_manifest(&record, EstateManifestEncryption::Encrypted);
    let manifest_bytes = std::fs::read(record.manifest_path()).unwrap();
    let location = match load_install_key(&dir, &backup) {
        Err(MigrationError::InstallKeyUnrecoverable { backup, .. }) => backup,
        other => panic!("premise: the absent key has a present but unusable backup, got {other:?}"),
    };
    assert!(std::fs::symlink_metadata(Path::new(&location)).is_err(),
            "premise: the path rebuilt from the error's text misses the damaged record");
    let expected = MigrationError::InstallKeyExists { path: backup_record.display().to_string() }.to_string();
    for result in [
        with_record_form_backup(&backup, || EstateOpenPosture::resolve_with_key_origin(&record)),
        EstateOpenPosture::resolve_file_with_key_origin(&db, true, manifest, Some(&backup)),
    ] {
        let error = result.expect_err("a damaged backup must not be replaced");
        assert!(matches!(&error, EstateOpenPostureError::KeyFileUnavailable { key, detail }
                if key == &dir.join(INSTALL_KEY_FILE) && detail == &expected),
                "the damaged record keeps its InstallKeyExists refusal: {error:?}");
        assert!(std::fs::symlink_metadata(dir.join(INSTALL_KEY_FILE)).is_err(), "no key was minted");
        assert_eq!(std::fs::read_dir(&folder).unwrap().count(), 1, "no backup record was added");
        assert_eq!(std::fs::read(&backup_record).unwrap(), damaged_bytes, "the damaged record was not replaced");
        assert_eq!(std::fs::read(record.manifest_path()).unwrap(), manifest_bytes, "the manifest is unchanged");
        assert_eq!(detect_estate_file_state(&db), EstateFileState::Absent, "no estate file was created");
    }
}
