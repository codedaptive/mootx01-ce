use std::path::Path;

use persistence_kit::{
    BackendConfiguration, EncryptionMode, EstateConfiguration, EstateEncryptionConfig, InstallKeyBackup,
    SqliteStorage, Storage, StorageResult, INSTALL_KEY_FILE,
};

use crate::estate_catalog::{EstateManifestEncryption, EstateRecord};
use super::{EstateOpenPosture, EstateOpenPostureKeyOrigin, EstateOpenPostureKind};
use super::test_support::{scratch, scratch_backup, with_record_form_backup, write_estate_manifest};

/// Opens the database with `encryption` and reads its catalog. The read answers
/// false, since no test table exists, and fails when the key does not fit the file.
fn read_with(db: &Path, backup: &InstallKeyBackup, encryption: EstateEncryptionConfig) -> StorageResult<bool> {
    let mut config = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: db.to_string_lossy().into_owned(), busy_timeout_secs: 5.0,
    }).with_install_key_backup(backup.clone());
    config.encryption_config = encryption;
    let storage = SqliteStorage::new(config)?;
    let present = storage.table_exists("probe")?;
    storage.close()?;
    Ok(present)
}

#[test]
fn resolve_file_with_key_origin_returns_config_for_each_posture() {
    use EncryptionMode::{FullDatabase, Off, Plaintext};
    use EstateManifestEncryption::{Encrypted, Off as OffWord, Plaintext as PlaintextWord};
    use EstateOpenPostureKeyOrigin::{Existing, Minted};
    use EstateOpenPostureKind::{ExistingEncrypted, ExistingPlaintext, NewEncrypted, NewPlaintextDeclared};

    let cases = [
        ("off", Some(OffWord), EstateOpenPostureKind::Off, false, Off, None, OffWord, None),
        ("new plaintext", Some(PlaintextWord), NewPlaintextDeclared, false, Plaintext, None, PlaintextWord, None),
        ("existing plaintext", None, ExistingPlaintext, false, Plaintext, None, PlaintextWord, None),
        ("new encrypted", None, NewEncrypted, false, FullDatabase, Some("install-whole-file"), Encrypted, Some(Minted)),
        ("existing encrypted", None, ExistingEncrypted, false, FullDatabase, Some("install-whole-file"), Encrypted, Some(Existing)),
        ("encryption pending", None, ExistingPlaintext, true, Plaintext, None, PlaintextWord, None),
    ];

    for (name, manifest, kind, pending, mode, key_identifier, word, expected_origin) in cases {
        let dir = scratch(name);
        let db = dir.join("estate.sqlite");
        let backup = scratch_backup(&dir);
        match name {
            "existing plaintext" | "encryption pending" => {
                std::fs::write(&db, b"SQLite format 3\0 and a body").unwrap();
                if pending {
                    std::fs::write(dir.join(INSTALL_KEY_FILE), [0x11u8; 32]).unwrap();
                }
            }
            "existing encrypted" => {
                EstateOpenPosture::resolve_file_with_key_origin(&db, true, None, Some(&backup)).unwrap();
                let config = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::Sqlite {
                    path: db.to_string_lossy().into_owned(), busy_timeout_secs: 5.0,
                }).with_install_key_backup(backup.clone());
                let storage = SqliteStorage::new(config).unwrap();
                storage.close().unwrap();
            }
            _ => {}
        }
        let (posture, config, origin, declaration) = EstateOpenPosture::resolve_file_with_key_origin(
            &db, true, manifest, Some(&backup),
        ).unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(posture.kind, kind, "{name}");
        assert_eq!(posture.encryption_pending, pending, "{name}");
        assert_eq!(config.mode, mode, "{name}");
        assert_eq!(config.key_identifier.as_deref(), key_identifier, "{name}");
        assert_eq!(EstateManifestEncryption::for_config(&config), word, "{name}");
        assert_eq!(origin, expected_origin, "{name}");
        assert_eq!(declaration, manifest, "{name}");
        if name == "off" {
            assert!(!dir.join(INSTALL_KEY_FILE).exists(), "{name}: an off open mints no key");
        }
        if mode == FullDatabase {
            // For the new estate the first open creates the file under the returned
            // key, so the open with db.key's bytes is what proves that key right.
            let held = EstateEncryptionConfig::full_database_with_key(std::fs::read(dir.join(INSTALL_KEY_FILE)).unwrap());
            let wrong = EstateEncryptionConfig::full_database_with_key(vec![0u8; 32]);
            assert!(!read_with(&db, &backup, config).unwrap(), "{name}: the returned config opens the file");
            assert!(!read_with(&db, &backup, held).unwrap(), "{name}: the file is keyed with db.key");
            assert!(read_with(&db, &backup, wrong).is_err(), "{name}: another key does not open the file");
        }
    }
}

#[test]
fn resolve_with_key_origin_returns_config_for_each_record_posture() {
    use EncryptionMode::{FullDatabase, Plaintext};
    use EstateOpenPostureKind::{ExistingPlaintext, NewEncrypted, NewPlaintextDeclared};

    let cases = [
        ("declared plaintext", Some(EstateManifestEncryption::Plaintext), NewPlaintextDeclared, false, Plaintext, None, None),
        ("full database", None, NewEncrypted, false, FullDatabase, Some("install-whole-file"), Some(EstateOpenPostureKeyOrigin::Minted)),
        ("pending", None, ExistingPlaintext, true, Plaintext, None, None),
        ("pending declared encrypted", Some(EstateManifestEncryption::Encrypted), ExistingPlaintext, true, Plaintext, None, None),
        ("key beside declared plaintext", Some(EstateManifestEncryption::Plaintext), ExistingPlaintext, false, Plaintext, None, None),
    ];

    for (name, manifest, kind, pending, mode, key_identifier, expected_origin) in cases {
        let dir = scratch(&format!("record {name}"));
        let record = EstateRecord::new("record-estate", &dir);
        if let Some(encryption) = manifest {
            write_estate_manifest(&record, encryption);
        }
        if kind == ExistingPlaintext {
            std::fs::write(record.database_path(), b"SQLite format 3\0 and a body").unwrap();
            std::fs::write(dir.join(INSTALL_KEY_FILE), [0x11u8; 32]).unwrap();
        }
        let backup = scratch_backup(&dir);
        let (posture, config, origin, _) = with_record_form_backup(&backup, || EstateOpenPosture::resolve_with_key_origin(&record))
            .unwrap_or_else(|error| panic!("{name}: {error}"));
        assert_eq!(origin, expected_origin, "{name}");
        let (short_posture, short_config, _) = with_record_form_backup(&backup, || EstateOpenPosture::resolve(&record))
            .unwrap_or_else(|error| panic!("{name}: resolve: {error}"));
        for (form, posture, config) in [("resolve_with_key_origin", posture, config), ("resolve", short_posture, short_config)] {
            assert_eq!((posture.kind, posture.encryption_pending), (kind, pending), "{name}: {form}");
            assert_eq!((config.mode, config.key_identifier.as_deref()), (mode, key_identifier), "{name}: {form}");
        }
        assert_eq!(EstateOpenPosture::encryption_pending(&record), Ok(pending), "{name}: probe");
    }
}

#[test]
fn resolve_returns_the_declaration_estate_json_holds() {
    use EstateManifestEncryption::{Encrypted, Plaintext};

    let plaintext: &[u8] = b"SQLite format 3\0 and a body";
    let ciphertext: &[u8] = &[0x9a; 64];
    for (name, contents, key, declared) in [
        ("encrypted on ciphertext", ciphertext, true, Some(Encrypted)),
        ("plaintext on plaintext", plaintext, false, Some(Plaintext)),
        ("encrypted on plaintext", plaintext, false, Some(Encrypted)),
        ("no estate.json", plaintext, false, None),
    ] {
        let root = scratch(&format!("declaration {name}"));
        let record = EstateRecord::new("estate", root.join("estate"));
        std::fs::create_dir_all(&record.directory).unwrap();
        let db = record.database_path();
        std::fs::write(&db, contents).unwrap();
        if key {
            std::fs::write(record.directory.join(INSTALL_KEY_FILE), [0x11u8; 32]).unwrap();
        }
        if let Some(encryption) = declared {
            write_estate_manifest(&record, encryption);
        }
        let backup = scratch_backup(&root);
        let answers = with_record_form_backup(&backup, || [
            ("resolve", EstateOpenPosture::resolve(&record).map(|r| r.2)),
            ("resolve_with_key_origin", EstateOpenPosture::resolve_with_key_origin(&record).map(|r| r.3)),
            ("resolve_file", EstateOpenPosture::resolve_file(&db, true, None, Some(&backup)).map(|r| r.2)),
            ("resolve_file_with_key_origin", EstateOpenPosture::resolve_file_with_key_origin(&db, true, None, Some(&backup)).map(|r| r.3)),
        ]);
        for (form, answer) in answers {
            assert_eq!(answer, Ok(declared), "{name}: {form}");
        }
    }
}
