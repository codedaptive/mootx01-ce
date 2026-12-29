// codechi:test rit
// Tests of the first-key mint refusals beside an encrypted estate or manifest.
// Over 150 lines: the tests of the first-key mint refusals; the conversion splits a test file only past 300 lines.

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
use super::EstateOpenPostureKeyOrigin;
use super::EstateOpenPostureKind;
use super::refusal_test_support::*;
use super::test_support::*;

#[test]
fn c1a_new_registered_estate_beside_an_encrypted_manifest_refuses_to_mint() {
    let dir = scratch("c1a-encrypted-manifest");
    let db = dir.join("estate.sqlite");
    let record = EstateRecord::new("c1a-estate", &dir);
    let manifest = write_estate_manifest(&record, EstateManifestEncryption::Encrypted);
    assert_eq!(manifest, Some(EstateManifestEncryption::Encrypted), "premise: the manifest declares encryption, so the open is encrypted");
    let manifest_bytes = std::fs::read(record.manifest_path()).unwrap();
    let backup = scratch_backup(&dir);
    let result = EstateOpenPosture::resolve_file_with_key_origin(&db, true, manifest, Some(&backup))
        .map(|(posture, _, _, _)| posture);
    assert_eq!(outcome_name(&result), "encryptedManifestWithoutKey",
               "a new estate beside its own encrypted manifest, with no key, is refused by the manifest");
    assert!(matches!(&result, Err(EstateOpenPostureError::EncryptedManifestWithoutKey { database, manifest })
            if database == &db && manifest == &record.manifest_path()),
            "the refusal carries the database and its own manifest: {result:?}");
    let text = result.expect_err("a new estate beside its own encrypted manifest is refused").to_string();
    assert_encrypted_manifest_refusal_text(&text, &db, &record.manifest_path());
    assert!(std::fs::symlink_metadata(&db).is_err(), "no estate file was created at the absent path");
    assert_encrypted_manifest_refusal_wrote_nothing(&dir, &record.manifest_path(), &manifest_bytes);
}

/// C1 (b): the estate's directory holds a ciphertext database under a name the
/// R-78 scan counts, a flat `<uuid>.sqlite` that classifies `Ciphertext`, and
/// has no manifest. The name is fixed so the test is deterministic. The scan
/// reports that bare file name as the blocking entry.
#[test]
fn c1b_new_registered_estate_beside_a_ciphertext_database_refuses_to_mint() {
    const OTHER_ESTATE: &str = "3f9a6c2e-8b1d-4e7a-9c05-2d4b8e1f6a73.sqlite";
    let dir = scratch("c1b-ciphertext-database");
    let other = dir.join(OTHER_ESTATE);
    std::fs::write(&other, [0x9au8; 64]).unwrap();
    assert_eq!(detect_estate_file_state(&other), EstateFileState::Ciphertext, "premise: the scan counts this file");
    let record = EstateRecord::new("c1b-estate", &dir);
    assert_eq!(EstateOpenPosture::manifest_encryption_of(&record).unwrap(), None,
               "premise: with no manifest the catalog's gate passes and declares nothing");
    assert_new_estate_refused_beside_encrypted_estate(&dir, OTHER_ESTATE);
    assert_eq!(std::fs::read(&other).unwrap(), vec![0x9au8; 64], "the ciphertext estate is left as it was");
}

#[test]
fn c2_new_registered_estate_in_an_empty_own_directory_still_mints() {
    let dir = scratch("c2-empty-own-directory");
    let db = dir.join("estate.sqlite");
    let backup = scratch_backup(&dir);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0, "premise: the directory is empty");
    let (posture, _, origin, _) = EstateOpenPosture::resolve_file_with_key_origin(&db, true, None, Some(&backup))
        .expect("a new registered estate in an empty directory opens");
    assert_eq!((posture.kind, origin), (EstateOpenPostureKind::NewEncrypted, Some(EstateOpenPostureKeyOrigin::Minted)));
    assert!(dir.join(INSTALL_KEY_FILE).is_file(), "the first key is created beside the database");
    assert_eq!(backup_records(&dir), 1, "the first key is backed up as it is created");
}

#[test]
fn c3a_an_empty_estate_file_beside_an_encrypted_manifest_is_refused_without_minting() {
    let dir = scratch("c3a-empty-encrypted-manifest");
    let db = dir.join("estate.sqlite");
    std::fs::write(&db, b"").unwrap();
    let record = EstateRecord::new("c3a-estate", &dir);
    let manifest = write_estate_manifest(&record, EstateManifestEncryption::Encrypted);
    assert_eq!(manifest, Some(EstateManifestEncryption::Encrypted), "premise: the manifest declares encryption, so the open is encrypted");
    let manifest_bytes = std::fs::read(record.manifest_path()).unwrap();
    let backup = scratch_backup(&dir);
    let result = EstateOpenPosture::resolve_file_with_key_origin(&db, true, manifest, Some(&backup))
        .map(|(posture, _, _, _)| posture);
    assert_eq!(outcome_name(&result), "encryptedManifestWithoutKey",
               "a zero-length estate file beside its own encrypted manifest, with no key, is refused by the manifest");
    assert!(matches!(&result, Err(EstateOpenPostureError::EncryptedManifestWithoutKey { database, manifest })
            if database == &db && manifest == &record.manifest_path()),
            "the refusal carries the database and its own manifest: {result:?}");
    let text = result.expect_err("a zero-length estate file beside an encrypted manifest is refused").to_string();
    assert_encrypted_manifest_refusal_text(&text, &db, &record.manifest_path());
    let meta = std::fs::symlink_metadata(&db).expect("the zero-length estate file is still there");
    assert!(meta.file_type().is_file() && meta.len() == 0, "the estate file is still a zero-length regular file");
    assert_encrypted_manifest_refusal_wrote_nothing(&dir, &record.manifest_path(), &manifest_bytes);
}

#[test]
fn r79_an_encrypted_manifest_with_a_surviving_backup_restores_its_key() {
    let dir = scratch("r79-manifest-backup");
    let db = dir.join("estate.sqlite");
    let backup = scratch_backup(&dir);
    let original = create_install_key(&dir, &backup).unwrap();
    std::fs::remove_file(dir.join(INSTALL_KEY_FILE)).unwrap();
    let record = EstateRecord::new("r79-estate", &dir);
    let manifest = write_estate_manifest(&record, EstateManifestEncryption::Encrypted);
    assert_eq!(manifest, Some(EstateManifestEncryption::Encrypted), "premise: the manifest declares encryption");
    let manifest_bytes = std::fs::read(record.manifest_path()).unwrap();
    let (posture, _, origin, _) = EstateOpenPosture::resolve_file_with_key_origin(&db, true, manifest, Some(&backup))
        .expect("an encrypted manifest with a backed-up key is not refused");
    assert_eq!((posture.kind, origin),
               (EstateOpenPostureKind::NewEncrypted, Some(EstateOpenPostureKeyOrigin::RecreatedFromBackup)));
    assert_eq!(std::fs::read(dir.join(INSTALL_KEY_FILE)).unwrap(), original,
               "the key file is recreated from the backup, not minted");
    assert_eq!(std::fs::read(record.manifest_path()).unwrap(), manifest_bytes, "the manifest is left as written");

    std::fs::remove_file(dir.join(INSTALL_KEY_FILE)).unwrap();
    let (posture, _, origin, _) = with_record_form_backup(&backup, || EstateOpenPosture::resolve_with_key_origin(&record))
        .expect("the record form restores the backed-up key too");
    assert_eq!((posture.kind, origin),
               (EstateOpenPostureKind::NewEncrypted, Some(EstateOpenPostureKeyOrigin::RecreatedFromBackup)));
    assert_eq!(std::fs::read(dir.join(INSTALL_KEY_FILE)).unwrap(), original,
               "the record form recreates the same key from the scratch backup");
    assert_eq!(backup_records(&dir), 1, "the restore adds no backup record");
    assert_eq!(std::fs::read(record.manifest_path()).unwrap(), manifest_bytes, "the manifest is left as written");
}

/// A damaged backup record still occupies its location. An encrypted
/// declaration must not hide `create_install_key`'s `InstallKeyExists` refusal.
#[test]
fn encrypted_manifest_with_a_damaged_backup_keeps_install_key_exists() {
    for empty_main in [false, true] {
        let dir = scratch(&format!("manifest-damaged-backup-{empty_main}"));
        let db = dir.join("estate.sqlite");
        let backup = scratch_backup(&dir);
        create_install_key(&dir, &backup).unwrap();
        std::fs::remove_file(dir.join(INSTALL_KEY_FILE)).unwrap();
        let backup_record = std::fs::read_dir(dir.join("key-backup")).unwrap()
            .next().unwrap().unwrap().path();
        let damaged_bytes = b"not a usable key backup record";
        std::fs::write(&backup_record, damaged_bytes).unwrap();
        let record = EstateRecord::new("damaged-backup-estate", &dir);
        let manifest = write_estate_manifest(&record, EstateManifestEncryption::Encrypted);
        let manifest_bytes = std::fs::read(record.manifest_path()).unwrap();
        if empty_main { std::fs::write(&db, b"").unwrap(); }
        assert!(matches!(load_install_key(&dir, &backup),
                Err(MigrationError::InstallKeyUnrecoverable { backup, .. })
                if backup == backup_record.display().to_string()),
                "premise: the absent key has a present but unusable backup");
        let expected = MigrationError::InstallKeyExists {
            path: backup_record.display().to_string(),
        }.to_string();
        let error = EstateOpenPosture::resolve_file_with_key_origin(&db, true, manifest, Some(&backup))
            .expect_err("a damaged backup must not be replaced");
        assert!(matches!(&error, EstateOpenPostureError::KeyFileUnavailable { key, detail }
                if key == &dir.join(INSTALL_KEY_FILE) && detail == &expected),
                "the existing backup retains its InstallKeyExists refusal: {error:?}");
        assert!(std::fs::symlink_metadata(dir.join(INSTALL_KEY_FILE)).is_err(), "no key was minted");
        assert_eq!(backup_records(&dir), 1, "no backup record was added");
        assert_eq!(std::fs::read(&backup_record).unwrap(), damaged_bytes, "the damaged record was not replaced");
        assert_eq!(std::fs::read(record.manifest_path()).unwrap(), manifest_bytes, "the manifest is unchanged");
        assert_eq!(detect_estate_file_state(&db), if empty_main { EstateFileState::Empty } else { EstateFileState::Absent });
    }
}
