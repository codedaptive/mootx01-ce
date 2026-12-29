use super::super::{
    clear_plaintext_declaration_before_key, encrypt_migration_in_order, record_encrypted_after_migration,
    write_encrypted_manifest, EncryptMigrationOutcome,
};
use super::support::tmp_home;
use genius_locus_kit::{EstateCatalog, EstateCatalogError, EstateManifestEncryption, EstateRecord};
use genius_locus_kit_migrations::ManifestRefreshError;

#[test]
fn the_steps_run_in_order() {
    use EncryptMigrationOutcome::*;
    use std::cell::RefCell;

    for (failure, expected_calls, expected_outcome) in [
        (None, vec!["clear", "key", "migrate", "record"], Recorded(7)),
        (Some("clear"), vec!["clear"], ClearFailed("clear".into())),
        (Some("key"), vec!["clear", "key"], KeyFailed("key".into())),
        (Some("migrate"), vec!["clear", "key", "migrate"], MigrateFailed("migrate".into())),
        (Some("record"), vec!["clear", "key", "migrate", "record"], RecordFailed(7, "record".into())),
    ] {
        let calls = RefCell::new(Vec::new());
        let run = |step: &'static str| {
            calls.borrow_mut().push(step);
            if failure == Some(step) { Err(step.to_string()) } else { Ok(()) }
        };
        let outcome = encrypt_migration_in_order(
            || run("clear"),
            || run("key").map(|()| "provided"),
            |key| {
                assert_eq!(key, "provided");
                run("migrate").map(|()| 7)
            },
            || run("record"),
        );
        assert_eq!(calls.into_inner(), expected_calls, "failure: {failure:?}");
        assert_eq!(outcome, expected_outcome, "failure: {failure:?}");
    }
}

#[test]
fn the_production_write_records_encrypted() {
    let scratch = tmp_home("production-write");
    let record = EstateRecord::new("work", &scratch);
    std::fs::write(record.manifest_path(),
        r#"{"fileVersion":1,"name":"work","schemaVersion":1,"formatVersion":{"major":1,"minor":8},"encryption":"plaintext","created":"2020-01-01T00:00:00Z"}"#,
    ).unwrap();
    std::fs::write(record.database_path(), [0xA7; 4096]).unwrap();
    record_encrypted_after_migration(&record, 0, write_encrypted_manifest).unwrap();
    assert_eq!(EstateCatalog::read_manifest(&record).unwrap().encryption, EstateManifestEncryption::Encrypted);
}

#[test]
fn zero_length_manifest_has_no_plaintext_declaration_to_remove() {
    let scratch = tmp_home("empty-manifest");
    let record = EstateRecord::new("work", &scratch);
    std::fs::write(record.manifest_path(), "").unwrap();
    let _guard = crate::test_support::CONFIGURATION_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    EstateCatalog::set_configuration_directory_override(Some(scratch.join("config")));
    let _reset = crate::test_support::ConfigurationOverrideReset;
    EstateCatalog::open().unwrap();
    assert!(!clear_plaintext_declaration_before_key(&record).unwrap());
    assert!(std::fs::read(record.manifest_path()).unwrap().is_empty());
}

#[test]
fn clear_plaintext_declaration_before_key_only_removes_a_plaintext_declaration() {
    let _guard = crate::test_support::CONFIGURATION_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let scratch = tmp_home("clear-before-key");
    EstateCatalog::set_configuration_directory_override(Some(scratch.join("config")));
    let _reset = crate::test_support::ConfigurationOverrideReset;
    let mut catalog = EstateCatalog::open().unwrap();
    for (name, encryption, cleared) in [
        ("plaintext", EstateManifestEncryption::Plaintext, true),
        ("encrypted", EstateManifestEncryption::Encrypted, false),
        ("off", EstateManifestEncryption::Off, false),
    ] {
        let record = EstateRecord::new(name, scratch.join(name));
        catalog.register(name, &record.directory, genius_locus_kit::EstateBackend::Sqlite).unwrap();
        let manifest = genius_locus_kit::EstateManifest::new(name, 1,
            genius_locus_kit::estate_format::EstateFormatVersion::V1_18, encryption, "2020-01-01T00:00:00Z");
        EstateCatalog::write_manifest(&manifest, &record).unwrap();
        std::fs::write(record.database_path(), b"SQLite format 3\0").unwrap();
        assert_eq!(clear_plaintext_declaration_before_key(&record).unwrap(), cleared, "{name}");
        assert_eq!(record.manifest_path().exists(), !cleared, "{name}");
    }
}

#[test]
fn record_encrypted_after_migration_writes_encrypted_without_a_declaration() {
    let scratch = tmp_home("after-migration");
    let record = EstateRecord::new("migrated", &scratch);
    for (name, fail) in [("write", false), ("refusal", true)] {
        let mut written = None;
        let result = record_encrypted_after_migration(
            &record,
            123,
            |target, encryption, declaration, now| {
                assert_eq!(target, &record, "{name}");
                written = Some((encryption, declaration, now));
                if fail {
                    return Err(ManifestRefreshError::Catalog(EstateCatalogError::UnwritableCatalog {
                        path: target.manifest_path(), detail: "write refused".into(),
                    }));
                }
                Ok(genius_locus_kit_migrations::ManifestRefreshOutcome::Written)
            },
        );
        assert_eq!(written, Some((EstateManifestEncryption::Encrypted, None, 123)), "{name}");
        if fail {
            assert!(result.unwrap_err().contains("write refused"));
        } else {
            assert_eq!(result, Ok(()));
        }
    }
}
