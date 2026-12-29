// codechi:test rit
// Tests of the record kind, backend, link-count and manifest gates.
// Over 150 lines: the tests of the record kind, backend, link-count and manifest gates; the conversion splits a test file only past 300 lines.

use persistence_kit::BackendConfiguration;
use persistence_kit::EstateConfiguration;
use persistence_kit::INSTALL_KEY_FILE;
use persistence_kit::SqliteStorage;
use persistence_kit::Storage;
use persistence_kit::create_install_key;
use persistence_kit::estate_migration::EstateFileState;
use persistence_kit::estate_migration::detect_estate_file_state;

use crate::estate_catalog::EstateBackend;
use crate::estate_catalog::EstateCatalogError;
use crate::estate_catalog::EstateManifestEncryption;
use crate::estate_catalog::EstateRecord;
use crate::estate_catalog::EstateRecordKind;
use super::EstateOpenPosture;
use super::EstateOpenPostureError;
use super::EstateOpenPostureKind;
use super::test_support::*;

#[test]
fn a_new_registered_estate_opens_keyed_and_reopens_as_encrypted() {
    let dir = scratch("keyed-open");
    let db = dir.join("estate.sqlite");
    let backup = scratch_backup(&dir);
    assert_eq!(EstateOpenPosture::resolve_file(&db, true, None, Some(&backup)).unwrap().0.kind,
               EstateOpenPostureKind::NewEncrypted);
    let config = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: db.to_string_lossy().into_owned(), busy_timeout_secs: 5.0,
    }).with_install_key_backup(backup.clone());
    let storage = SqliteStorage::new(config).expect("keyed open");
    assert!(!storage.encryption_pending());
    storage.close().unwrap();
    drop(storage);
    assert_eq!(detect_estate_file_state(&db), EstateFileState::Ciphertext, "the estate was created encrypted");
    assert_eq!(EstateOpenPosture::resolve_file(&db, true, None, Some(&backup)).unwrap().0.kind,
               EstateOpenPostureKind::ExistingEncrypted);
}

#[test]
fn a_transient_or_declared_plaintext_estate_mints_nothing() {
    let dir = scratch("plaintext");
    let db = dir.join("estate.sqlite");
    let backup = scratch_backup(&dir);
    let (transient, _, _) = EstateOpenPosture::resolve_file(&db, false, None, Some(&backup)).unwrap();
    assert_eq!(transient.kind, EstateOpenPostureKind::NewPlaintextDeclared);
    let (declared, config, _) = EstateOpenPosture::resolve_file(&db, true, Some(EstateManifestEncryption::Plaintext), Some(&backup)).unwrap();
    assert_eq!(declared.kind, EstateOpenPostureKind::NewPlaintextDeclared);
    assert!(declared.is_plaintext());
    assert_eq!(EstateManifestEncryption::for_config(&config), EstateManifestEncryption::Plaintext);
    assert!(!dir.join(INSTALL_KEY_FILE).exists(), "no key for a plaintext estate");
    assert_eq!(backup_records(&dir), 0);
}

#[test]
fn a_transient_ciphertext_estate_is_refused_even_with_a_key_file() {
    let dir = scratch("transient-ciphertext");
    let db = dir.join("estate.sqlite");
    std::fs::write(&db, [0x9au8; 64]).unwrap();
    std::fs::write(dir.join(INSTALL_KEY_FILE), [0x11u8; 32]).unwrap();
    let backup = scratch_backup(&dir);
    let result = EstateOpenPosture::resolve_file(&db, false, None, Some(&backup));
    if cfg!(feature = "harness-keyfile") {
        assert_eq!(result.unwrap().0.kind, EstateOpenPostureKind::ExistingEncrypted);
    } else {
        assert!(matches!(result, Err(EstateOpenPostureError::EncryptedEstateKeyMissing { .. })),
                "a transient estate has no custody; the key file beside it is not consulted");
        assert_eq!(EstateOpenPosture::resolve_file(&db, true, None, Some(&backup)).unwrap().0.kind,
                   EstateOpenPostureKind::ExistingEncrypted);
    }
}

/// R-55, EstateEncryption Caller duty 9: a zero-length estate file that
/// another name also links to classifies `Ciphertext`, and the open refuses
/// it with the "has other links" text naming the path. The key exists and
/// is left exactly as it was: nothing is loaded into SQLCipher, nothing is
/// minted, no backup record is added, and the file stays zero-length. A
/// transient record, which may hold no key, gets the same refusal.
#[cfg(unix)]
#[test]
fn an_empty_estate_file_with_a_second_hard_link_is_refused_with_the_other_links_text() {
    let dir = scratch("empty-linked");
    let db = dir.join("estate.sqlite");
    let backup = scratch_backup(&dir);
    let key = create_install_key(&dir, &backup).unwrap();
    std::fs::write(&db, b"").unwrap();
    std::fs::hard_link(&db, dir.join("another-name.sqlite")).unwrap();
    assert_eq!(detect_estate_file_state(&db), EstateFileState::Ciphertext, "premise: R-55 classifies it ciphertext");
    for registered in [true, false] {
        for manifest in [None, Some(EstateManifestEncryption::Off)] {
            let error = EstateOpenPosture::resolve_file(&db, registered, manifest, Some(&backup))
                .expect_err("an estate file with other links is refused, never opened");
            assert!(matches!(&error, EstateOpenPostureError::EstateFileHasOtherLinks { database } if database == &db),
                    "registered {registered}, manifest {manifest:?}: {error:?}");
            let text = error.to_string();
            assert!(text.contains(&db.display().to_string()), "the refusal names the path: {text}");
            assert!(text.contains("has other links"), "registered {registered}, manifest {manifest:?}: {text}");
        }
    }
    assert_eq!(std::fs::read(dir.join(INSTALL_KEY_FILE)).unwrap(), key, "the key is untouched");
    assert_eq!(backup_records(&dir), 1, "no second backup record: nothing was minted");
    assert_eq!(std::fs::metadata(&db).unwrap().len(), 0, "the estate file is untouched");
}

#[test]
fn a_postgresql_record_has_no_file_posture() {
    let record = EstateRecord::with("pg", "/tmp/pg", EstateRecordKind::Registered,
                                    EstateBackend::Postgresql { connection_string: "postgresql://h/d".into() });
    assert!(matches!(EstateOpenPosture::resolve(&record), Err(EstateOpenPostureError::BackendHasNoDatabaseFile { .. })));
}

#[test]
fn a_refused_manifest_refuses_the_open_and_an_absent_one_does_not() {
    let dir = scratch("manifest-gate");
    let record = EstateRecord::with("scratch", dir.join("scratch"), EstateRecordKind::Transient, EstateBackend::Sqlite);
    std::fs::create_dir_all(&record.directory).unwrap();
    assert_eq!(EstateOpenPosture::resolve(&record).unwrap().0.kind, EstateOpenPostureKind::NewPlaintextDeclared);
    std::fs::write(record.manifest_path(),
        r#"{"fileVersion":1,"name":"scratch","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"plaintext","created":"2026-09-08T00:00:00Z","path":"/elsewhere"}"#).unwrap();
    match EstateOpenPosture::resolve(&record) {
        Err(EstateOpenPostureError::ManifestRefused(EstateCatalogError::UnreadableEstateManifest { detail, .. })) =>
            assert!(detail.contains("path"), "{detail}"),
        other => panic!("expected ManifestRefused, got {other:?}"),
    }
    std::fs::write(record.manifest_path(),
        r#"{"fileVersion":1,"name":"other","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"plaintext","created":"2026-09-08T00:00:00Z"}"#).unwrap();
    assert!(matches!(EstateOpenPosture::resolve(&record), Err(EstateOpenPostureError::ManifestRefused(_))));
    std::fs::write(record.manifest_path(),
        r#"{"fileVersion":1,"name":"scratch","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"plaintext","created":"2026-09-08T00:00:00Z"}"#).unwrap();
    assert_eq!(EstateOpenPosture::manifest_encryption_of(&record).unwrap(), Some(EstateManifestEncryption::Plaintext));
    std::fs::remove_file(record.manifest_path()).unwrap();
    let elsewhere = dir.join("elsewhere.sqlite");
    std::fs::write(&elsewhere, b"x").unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(&elsewhere, record.database_path()).unwrap();
        assert!(matches!(EstateOpenPosture::resolve(&record), Err(EstateOpenPostureError::ManifestRefused(_))));
    }
}

/// The manifest gate on a linked estate directory. A registered record whose
/// directory is a symbolic link to a real estate is refused. With a manifest,
/// the manifest is read through the link and the catalog's read refuses it.
/// Without one, the posture's own directory check is the only gate: removing
/// the `verify_files_stay_inside` call in `manifest_encryption_of` makes
/// the second assertion fail.
#[cfg(unix)]
#[test]
fn a_linked_estate_directory_is_refused_by_the_manifest_gate() {
    let dir = scratch("linked-directory-gate");
    let real = dir.join("real/work");
    std::fs::create_dir_all(&real).unwrap();
    let manifest = real.join("estate.json");
    std::fs::write(&manifest,
        r#"{"fileVersion":1,"name":"work","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"plaintext","created":"2026-09-08T00:00:00Z"}"#).unwrap();
    std::fs::write(real.join("estate.sqlite"), b"x").unwrap();
    std::fs::create_dir_all(dir.join("links")).unwrap();
    let link = dir.join("links/work");
    std::os::unix::fs::symlink(&real, &link).unwrap();
    let record = EstateRecord::with("work", &link, EstateRecordKind::Registered, EstateBackend::Sqlite);
    let expected = format!("'{}' is a symbolic link, not an estate directory", link.display());

    // With a manifest, the manifest is read through the link and the catalog refuses it.
    match EstateOpenPosture::manifest_encryption_of(&record) {
        Err(EstateOpenPostureError::ManifestRefused(EstateCatalogError::UnreadableEstateManifest { detail, .. })) =>
            assert_eq!(detail, expected, "with a manifest"),
        other => panic!("with a manifest: expected ManifestRefused, got {other:?}"),
    }
    // Without a manifest, the posture's own directory check is the only gate.
    std::fs::remove_file(&manifest).unwrap();
    match EstateOpenPosture::manifest_encryption_of(&record) {
        Err(EstateOpenPostureError::ManifestRefused(EstateCatalogError::UnreadableEstateManifest { detail, .. })) =>
            assert_eq!(detail, expected, "without a manifest"),
        other => panic!("without a manifest: expected ManifestRefused, got {other:?}"),
    }
}
