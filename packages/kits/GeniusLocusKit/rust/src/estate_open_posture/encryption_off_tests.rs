// codechi:test rit

use std::path::Path;

use persistence_kit::EncryptionMode;
use persistence_kit::INSTALL_KEY_FILE;
use persistence_kit::estate_migration::EstateFileState;
use persistence_kit::estate_migration::detect_estate_file_state;

use crate::estate_catalog::EstateManifestEncryption;
use crate::estate_catalog::EstateRecord;
use super::EstateOpenPosture;
use super::EstateOpenPostureError;
use super::EstateOpenPostureKind;
use super::test_support::*;

#[test]
fn provide_new_estate_key_refuses_an_estate_that_records_encryption_off() {
    let mut failures = Vec::new();
    let off = Some(EstateManifestEncryption::Off);
    for (file, bytes, state, argument) in [
        ("absent", None, EstateFileState::Absent, off),
        ("empty", Some(b"".to_vec()), EstateFileState::Empty, off),
        ("plaintext", Some(b"SQLite format 3\0 and a body".to_vec()), EstateFileState::Plaintext, off),
        ("ciphertext", Some(vec![0x9au8; 64]), EstateFileState::Ciphertext, off),
    ] {
        let dir = scratch(&format!("off-provide-{file}"));
        let db = dir.join("estate.sqlite");
        if let Some(content) = &bytes { std::fs::write(&db, content).unwrap(); }
        assert_eq!(detect_estate_file_state(&db), state, "premise: {file}");
        let backup = scratch_backup(&dir);
        let result = EstateOpenPosture::provide_new_estate_key(&db, true, argument, Some(&backup));
        let text = result.as_ref().err().map(ToString::to_string);
        let key_written = std::fs::symlink_metadata(dir.join(INSTALL_KEY_FILE)).is_ok();
        let observed = (result, text, key_written, backup_records(&dir), std::fs::read(&db).ok());
        let expected = (
            Err(EstateOpenPostureError::EstateEncryptionOff { database: db.clone() }),
            Some(format!(
                "the estate at {} records encryption off: it has no key, and none is read, made or restored for it",
                db.display()
            )),
            false,
            0,
            bytes,
        );
        if observed != expected { failures.push(format!("{file}: got {observed:?}, expected {expected:?}")); }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn resolve_file_with_key_origin_reads_directory_manifest_for_decision_and_key_effects() {
    let mut failures = Vec::new();
    let mut rows = vec![
        ("absent-off", None, Some("estate"), None, "off"),
        ("ciphertext-off", Some(vec![0x9a; 64]), Some("estate"), None, "contradiction"),
        ("ciphertext-explicit-encrypted", Some(vec![0x9a; 64]), Some("estate"), Some(EstateManifestEncryption::Encrypted), "missing"),
        ("absent-explicit-encrypted", None, Some("estate"), Some(EstateManifestEncryption::Encrypted), "key-off"),
        ("foreign-name", None, Some("someone-else"), None, "refused"),
        ("not-json", None, None, None, "refused"),
        ("foreign-name-ciphertext", Some(vec![0x9a; 64]), Some("someone-else"), None, "refused"),
        ("explicit-plaintext", None, Some("estate"), Some(EstateManifestEncryption::Plaintext), "plaintext"),
    ];
    #[cfg(unix)]
    rows.push(("symlink", None, None, None, "refused"));
    for (row, bytes, manifest_name, argument, expected) in rows {
        let result = std::panic::catch_unwind(|| {
            let root = scratch(&format!("resolve-file-{row}"));
            let dir = root.join("estate");
            std::fs::create_dir_all(&dir).unwrap();
            let db = dir.join("estate.sqlite");
            if let Some(content) = &bytes { std::fs::write(&db, content).unwrap(); }
            if let Some(name) = manifest_name {
                write_estate_manifest(&EstateRecord::new(name, &dir), EstateManifestEncryption::Off);
            }
            if row == "not-json" { std::fs::write(dir.join("estate.json"), b"not JSON").unwrap(); }
            #[cfg(unix)]
            if row == "symlink" {
                let target = root.join("outside.sqlite");
                std::fs::write(&target, b"SQLite format 3\0 and a body").unwrap();
                std::os::unix::fs::symlink(target, &db).unwrap();
            }
            let backup = scratch_backup(&dir);
            let actual = EstateOpenPosture::resolve_file_with_key_origin(&db, true, argument, Some(&backup));
            match expected {
                "off" => {
                    let (posture, _, origin, _) = actual.unwrap();
                    assert_eq!((posture.kind, posture.encryption_pending, origin), (EstateOpenPostureKind::Off, false, None));
                }
                "plaintext" => {
                    let (posture, _, origin, _) = actual.unwrap();
                    assert_eq!((posture.kind, posture.encryption_pending, origin), (EstateOpenPostureKind::NewPlaintextDeclared, false, None));
                }
                "contradiction" => assert!(matches!(&actual, Err(EstateOpenPostureError::DeclarationContradictsEncryptedFile { database, declared: EstateManifestEncryption::Off }) if database == &db), "{actual:?}"),
                "missing" => assert!(matches!(&actual, Err(EstateOpenPostureError::EncryptedEstateKeyMissing { database, detail, .. })
                    if database == &db && detail.contains("records encryption off")), "{actual:?}"),
                "key-off" => assert!(matches!(&actual, Err(EstateOpenPostureError::EstateEncryptionOff { database })
                    if database == &db), "{actual:?}"),
                "refused" => assert!(matches!(&actual, Err(EstateOpenPostureError::ManifestRefused(_))), "{actual:?}"),
                _ => unreachable!(),
            }
            assert!(std::fs::symlink_metadata(dir.join(INSTALL_KEY_FILE)).is_err());
            assert_eq!(backup_records(&dir), 0);
            if row != "symlink" { assert_eq!(std::fs::read(&db).ok(), bytes); }
        });
        if result.is_err() { failures.push(row); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}

#[test]
fn explicit_encrypted_resolves_with_foreign_off_manifest() {
    let root = scratch("foreign-off-explicit-encrypted");
    let dir = root.join("estate");
    std::fs::create_dir_all(&dir).unwrap();
    let db = dir.join("estate.sqlite");
    std::fs::write(&db, [0x9au8; 64]).unwrap();
    // A new key cannot be created beside ciphertext, so seed the existing key directly.
    std::fs::write(dir.join(INSTALL_KEY_FILE), [0x11u8; 32]).unwrap();
    write_estate_manifest(&EstateRecord::new("someone-else", &dir), EstateManifestEncryption::Off);
    let backup = scratch_backup(&dir);
    let (posture, _, origin, _) = EstateOpenPosture::resolve_file_with_key_origin(
        &db, true, Some(EstateManifestEncryption::Encrypted), Some(&backup),
    ).unwrap();
    assert_eq!(posture.kind, EstateOpenPostureKind::ExistingEncrypted);
    assert_eq!(origin, Some(super::EstateOpenPostureKeyOrigin::Existing));
}

#[test]
fn renamed_record_resolves_existing_encrypted() {
    let dir = scratch("renamed-record");
    let record = EstateRecord::new("renamed-estate", &dir);
    std::fs::write(record.database_path(), [0x9au8; 64]).unwrap();
    // A new key cannot be created beside ciphertext, so seed the existing key directly.
    std::fs::write(dir.join(INSTALL_KEY_FILE), [0x11u8; 32]).unwrap();
    write_estate_manifest(&record, EstateManifestEncryption::Encrypted);
    let backup = scratch_backup(&dir);
    let (posture, config, origin, _) = with_record_form_backup(&backup, || EstateOpenPosture::resolve_with_key_origin(&record)).unwrap();
    assert_eq!(posture.kind, EstateOpenPostureKind::ExistingEncrypted);
    assert_eq!((config.mode, config.key_identifier.as_deref()), (EncryptionMode::FullDatabase, Some("install-whole-file")));
    assert_eq!(origin, Some(super::EstateOpenPostureKeyOrigin::Existing));
}

#[test]
fn directory_record_uses_current_directory_for_bare_file() {
    let current = std::env::current_dir().unwrap();
    let record = EstateOpenPosture::directory_record(Path::new("estate.sqlite"));
    assert_eq!(record.name, current.file_name().unwrap().to_string_lossy());
    assert_eq!(record.directory, current);
}

#[cfg(unix)]
#[test]
fn directory_record_preserves_parent_and_uses_lossy_name() {
    use std::os::unix::ffi::OsStrExt;
    let mut failures = Vec::new();
    for (component, expected_name) in [
        (std::ffi::OsStr::from_bytes(b"caf\xff"), "caf\u{fffd}"),
        (std::ffi::OsStr::from_bytes(b"estate"), "estate"),
    ] {
        let result = std::panic::catch_unwind(|| {
            let parent = Path::new("/scratch").join(component);
            let record = EstateOpenPosture::directory_record(&parent.join("estate.sqlite"));
            assert_eq!(record.name, expected_name);
            assert_eq!(record.directory, parent);
        });
        if result.is_err() { failures.push(expected_name); }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
