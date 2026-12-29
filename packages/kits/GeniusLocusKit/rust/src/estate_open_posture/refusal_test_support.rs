// Shared setup of the mint refusal and backup record tests.

use std::path::Path;
use std::path::PathBuf;

use persistence_kit::INSTALL_KEY_FILE;
use persistence_kit::create_install_key;
use persistence_kit::estate_migration::EstateFileState;
use persistence_kit::estate_migration::MigrationError;
use persistence_kit::estate_migration::detect_estate_file_state;
use persistence_kit::load_install_key;

use crate::estate_catalog::EstateManifestEncryption;
use crate::estate_catalog::EstateRecord;
use super::EstateOpenPosture;
use super::EstateOpenPostureError;
use super::test_support::*;

/// Runs the posture for a registered NEW estate at `dir/estate.sqlite` (absent)
/// with no manifest of its own, while `dir` already holds another encrypted
/// estate, and checks the R-78 refusal. With no encrypted declaration the
/// open reaches `create_install_key` through `provide_new_estate_key`, whose
/// R-78 scan refuses, so the posture reports
/// `InstallKeyRefusedBesideEncryptedEstate` and writes nothing: no key file,
/// no backup record, no estate file. `expected_estate` is the bare name of
/// the `*.sqlite` ciphertext the scan reports for the directory. An own
/// encrypted `estate.json` never gets here: it refuses earlier as
/// `EncryptedManifestWithoutKey`.
pub(super) fn assert_new_estate_refused_beside_encrypted_estate(dir: &Path, expected_estate: &str) {
    let db = dir.join("estate.sqlite");
    let backup = scratch_backup(dir);
    let key = dir.join(INSTALL_KEY_FILE);
    let err = EstateOpenPosture::resolve_file_with_key_origin(&db, true, None, Some(&backup))
        .expect_err("a new estate beside an encrypted estate is refused, not minted");
    let EstateOpenPostureError::InstallKeyRefusedBesideEncryptedEstate { key: refused_key, estate, detail } = &err else {
        panic!("expected InstallKeyRefusedBesideEncryptedEstate, got {err:?}");
    };
    // The key path is the one beside the database, as the other key errors name it.
    assert_eq!(refused_key, &key, "the refusal names the key path beside the database");
    assert_eq!(estate.as_str(), expected_estate, "the refusal names the lowest blocking entry");
    // The Display is the library's fix-it text, as given, and not reworded.
    assert_eq!(err.to_string(), *detail, "the Display is the detail as given");
    assert!(detail.contains("MOOTx01 will not make a new key"), "the library's fix-it text: {detail}");
    // The detail must equal what `create_install_key` raises for this directory.
    // The text names the key path and the backup record, which depend on the
    // directory, so the comparison runs on the same directory. A refused create
    // writes nothing, so this second call leaves the directory as the posture did.
    let direct = create_install_key(dir, &backup).expect_err("create_install_key refuses the same directory");
    let MigrationError::InstallKeyMissingForEncryptedEstate { estate: library_estate, .. } = &direct else {
        panic!("create_install_key should refuse with InstallKeyMissingForEncryptedEstate, got {direct:?}");
    };
    assert_eq!(library_estate.as_str(), expected_estate, "the library names the same blocking entry");
    assert_eq!(detail, &direct.to_string(), "the detail is the MigrationError text, as create_install_key raises it");
    // Nothing was written: no key, no backup record, no estate file.
    assert!(std::fs::symlink_metadata(&key).is_err(), "no db.key was written");
    assert_eq!(backup_records(dir), 0, "no backup record was written");
    assert!(!db.exists(), "no estate file was created at the absent path");
}

/// A backup folder whose path is not UTF-8: `dir/key-backup-<0xff>`.
#[cfg(unix)]
pub(super) fn non_utf8_backup_folder(dir: &Path) -> PathBuf {
    use std::os::unix::ffi::OsStrExt as _;
    dir.join(std::ffi::OsStr::from_bytes(b"key-backup-\xff"))
}

/// `EILSEQ`, the errno a filesystem that stores names as UTF-8 returns for a
/// name that is not (Darwin's value).
#[cfg(target_os = "macos")]
pub(super) const EILSEQ: i32 = 92;
/// `EILSEQ` (Linux's value).
#[cfg(target_os = "linux")]
pub(super) const EILSEQ: i32 = 84;

/// The catalog accepts the own manifest even when another ciphertext file
/// sorts first. That sibling must not change the named refusal or its footprint.
pub(super) fn assert_own_manifest_refusal_with_earlier_ciphertext(empty_main: bool, sibling_name: &str) {
    let dir = scratch(&format!("manifest-earlier-{sibling_name}-{empty_main}"));
    let db = dir.join("estate.sqlite");
    let record = EstateRecord::new("own-estate", &dir);
    write_estate_manifest(&record, EstateManifestEncryption::Encrypted);
    if empty_main { std::fs::write(&db, b"").unwrap(); }
    let sibling = dir.join(sibling_name);
    let sibling_bytes = [0x9au8; 16];
    std::fs::write(&sibling, sibling_bytes).unwrap();
    let declaration = EstateOpenPosture::manifest_encryption_of(&record).unwrap();
    assert_eq!(declaration, Some(EstateManifestEncryption::Encrypted), "premise: the catalog accepts the encrypted manifest with its ciphertext sibling");
    let manifest = record.manifest_path();
    let manifest_bytes = std::fs::read(&manifest).unwrap();
    let backup = scratch_backup(&dir);
    let initial_state = if empty_main { EstateFileState::Empty } else { EstateFileState::Absent };
    assert_eq!(detect_estate_file_state(&db), initial_state);
    assert_eq!(detect_estate_file_state(&sibling), EstateFileState::Ciphertext);
    assert!(std::fs::symlink_metadata(dir.join(INSTALL_KEY_FILE)).is_err(), "premise: no custody key");

    // Both forms run against the same scratch backup, which holds no record.
    // The record form, which takes no backup argument, is given it through
    // the record-form seam, so the shipping record path is exercised without
    // touching the real `$HOME`. Neither resolver may create the record or
    // its folder.
    assert!(matches!(load_install_key(&dir, &backup), Err(MigrationError::InstallKeyUnrecoverable { .. })),
            "premise: the estate has no key and no backup record");
    assert!(std::fs::symlink_metadata(dir.join("key-backup")).is_err(), "premise: no scratch backup folder");
    for result in [
        with_record_form_backup(&backup, || EstateOpenPosture::resolve_with_key_origin(&record)),
        EstateOpenPosture::resolve_file_with_key_origin(&db, true, declaration, Some(&backup)),
    ] {
        assert_encrypted_manifest_refusal_wrote_nothing(&dir, &manifest, &manifest_bytes);
        assert!(std::fs::symlink_metadata(dir.join("key-backup")).is_err(), "no backup directory was created");
        assert_eq!(detect_estate_file_state(&db), initial_state, "the main database was not created or changed");
        if empty_main { assert!(std::fs::read(&db).unwrap().is_empty()); }
        assert_eq!(std::fs::read(&sibling).unwrap(), sibling_bytes, "the ciphertext sibling is unchanged");
        let error = result.expect_err("the own encrypted manifest must refuse the open");
        assert!(matches!(&error, EstateOpenPostureError::EncryptedManifestWithoutKey { database, manifest: refused_manifest }
                if database == &db && refused_manifest == &manifest),
                "expected EncryptedManifestWithoutKey naming the own database and manifest, got {error:?}");
        assert_encrypted_manifest_refusal_text(&error.to_string(), &db, &manifest);
        assert_eq!(error.to_string(), format!(
            "the estate at {} cannot be opened: its manifest {} declares it encrypted, but its database file holds no data and no key was ever made for it. An estate left this way was created manifest-first, before its key. MOOTx01 will not make a key for an estate whose manifest already declares encryption. The estate holds no data: remove it and create it again.",
            db.display(), manifest.display()));
    }
}
