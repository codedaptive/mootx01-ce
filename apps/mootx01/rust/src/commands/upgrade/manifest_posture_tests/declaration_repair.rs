// codechi:test rit
use super::*;

#[test]
fn clear_plaintext_declaration_truth_table() {
    let _guard = crate::test_support::CONFIGURATION_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let scratch = crate::test_support::ScratchDir::new("repair-clear");
    EstateCatalog::set_configuration_directory_override(Some(scratch.join("config")));
    let _reset = crate::test_support::ConfigurationOverrideReset;
    let mut catalog = EstateCatalog::open().unwrap();
    for (name, database, expected) in [
        ("absent", None, Ok(true)),
        ("plaintext", Some(&b"SQLite format 3\0"[..]), Ok(true)),
        ("empty-manifest", None, Ok(false)),
        ("empty-database", Some(&b""[..]), Ok(false)),
        ("ciphertext", Some(&b"ciphertext fixture"[..]), Err("mootx01 upgrade: estate posture refused: the estate's manifest declares a plaintext estate, but the file is not a plaintext SQLite database (encrypted, or not a database). The declaration is left in place: a plaintext declaration is cleared only over a plaintext or absent database file.".to_string())),
    ] {
        let record = registered_sqlite(&scratch, name);
        catalog.register(name, &record.directory, EstateBackend::Sqlite).unwrap();
        declare(&record, EstateFormatVersion::V1_18, EstateManifestEncryption::Plaintext);
        if name == "empty-manifest" {
            std::fs::write(record.manifest_path(), b"").unwrap();
        }
        if let Some(bytes) = database {
            std::fs::write(record.database_path(), bytes).unwrap();
        }
        let before = std::fs::read(record.manifest_path()).unwrap();
        let result = clear_plaintext_declaration_before_key(&record).map_err(|e| e.to_string());
        assert_eq!(result, expected, "{name}");
        if expected == Ok(true) {
            assert!(!record.manifest_path().exists(), "{name}");
        } else {
            assert_eq!(std::fs::read(record.manifest_path()).unwrap(), before, "{name}");
        }
        assert!(!record.directory.join("db.key").exists(), "{name}");
    }
}

#[test]
fn declaration_repair_removes_then_refreshes_to_encrypted_with_a_key() {
    let scratch = crate::test_support::ScratchDir::new("repair-success");
    let record = registered_sqlite(&scratch, "work");
    declare(&record, EstateFormatVersion::V1_18, EstateManifestEncryption::Plaintext);
    let backup = persistence_kit::InstallKeyBackup::Directory(scratch.join("backup"));
    let _guard = crate::test_support::CONFIGURATION_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    EstateCatalog::set_configuration_directory_override(Some(scratch.join("config")));
    let _reset = crate::test_support::ConfigurationOverrideReset;
    EstateCatalog::open().unwrap().register("work", &record.directory, EstateBackend::Sqlite).unwrap();
    let cleared = std::cell::RefCell::new(Vec::new());
    let result = refresh_manifest_with(&record, &mint_schema_upgrade_admission(), 1_700_000_000_123, |target| {
        let result = clear_plaintext_declaration_before_key(target);
        cleared.borrow_mut().push(result.as_ref().ok().copied());
        result
    }, || {
        assert!(!record.manifest_path().exists(), "the declaration is gone before the key is provided");
        Ok(backup)
    });
    assert!(result.is_ok(), "a successful repair passes the step: {result:?}");
    assert_eq!(*cleared.borrow(), [Some(true)], "the remover ran once and cleared");
    assert!(record.directory.join("db.key").is_file(), "the refresh provided the key");
    let manifest = EstateCatalog::read_manifest(&record).unwrap();
    assert_eq!(manifest.encryption, EstateManifestEncryption::Encrypted);
    assert_eq!(manifest.format_version, EstateFormatVersion::V1_19);
    let backup = persistence_kit::InstallKeyBackup::Directory(scratch.join("backup"));
    refresh_manifest_with(&record, &mint_schema_upgrade_admission(), 1_700_000_000_123, |target| {
        let result = clear_plaintext_declaration_before_key(target);
        cleared.borrow_mut().push(result.as_ref().ok().copied());
        result
    }, || Ok(backup)).unwrap();
    assert_eq!(
        *cleared.borrow(), [Some(true), Some(false)],
        "the second run calls the remover, which clears nothing over the encrypted declaration"
    );
    assert_eq!(EstateCatalog::read_manifest(&record).unwrap().encryption, EstateManifestEncryption::Encrypted);
}

#[test]
fn declaration_repair_failure_writes_nothing_and_returns_false() {
    let scratch = crate::test_support::ScratchDir::new("repair-fail-closed");
    let record = registered_sqlite(&scratch, "work");
    declare(&record, EstateFormatVersion::V1_18, EstateManifestEncryption::Plaintext);
    let before = std::fs::read(record.manifest_path()).unwrap();
    let calls = std::cell::Cell::new(0u32);
    let result = refresh_manifest_with(
        &record,
        &mint_schema_upgrade_admission(),
        1_700_000_000_123,
        |_| { calls.set(calls.get() + 1); Err(StepCause::refused("catalog is read-only")) },
        || panic!("no backup is resolved after a failed repair"),
    );
    assert_eq!(repair_reason(result), "catalog is read-only", "a failed repair fails the step with its cause");
    assert_eq!(calls.get(), 1);
    assert_eq!(std::fs::read(record.manifest_path()).unwrap(), before, "estate.json is unchanged");
    assert!(!record.directory.join("db.key").exists(), "no key was made");
    assert!(!record.database_path().exists(), "no database file was made");
}

#[test]
fn a_removal_bound_to_another_directory_fails_with_record_mismatch() {
    use genius_locus_kit::EstateCatalogError;

    let _guard = crate::core::estate_adoption::CONFIGURATION_TEST_LOCK
        .lock().unwrap_or_else(|p| p.into_inner());
    let scratch = crate::test_support::ScratchDir::new("repair-record-mismatch");
    EstateCatalog::set_configuration_directory_override(Some(scratch.join("config")));
    let _reset = crate::test_support::ConfigurationOverrideReset;

    let registered_dir = scratch.join("registered");
    std::fs::create_dir_all(&registered_dir).unwrap();
    let mut catalog = EstateCatalog::open().unwrap();
    catalog.register("work", &registered_dir, EstateBackend::Sqlite).unwrap();
    let registered = EstateCatalog::load().unwrap().record_named("work").unwrap().clone();
    let inspected = registered_sqlite(&scratch, "work");
    declare(&registered, EstateFormatVersion::V1_18, EstateManifestEncryption::Plaintext);
    declare(&inspected, EstateFormatVersion::V1_18, EstateManifestEncryption::Plaintext);
    let registered_before = std::fs::read(registered.manifest_path()).unwrap();
    let inspected_before = std::fs::read(inspected.manifest_path()).unwrap();

    let err = refresh_manifest_with(
        &inspected,
        &mint_schema_upgrade_admission(),
        1_700_000_000_123,
        clear_plaintext_declaration_before_key,
        || panic!("no backup is resolved after a refused removal"),
    ).expect_err("a mismatched record must fail the repair");
    let StepCause::Owner { cause, .. } = &err else {
        panic!("expected catalog owner failure, got {err:?}");
    };
    assert_eq!(
        cause.as_ref().as_any().downcast_ref::<EstateCatalogError>(),
        Some(&EstateCatalogError::RecordMismatch {
            name: "work".into(),
            expected_directory: inspected.directory.clone(),
            actual_directory: registered.directory.clone(),
        }),
    );
    assert_eq!(err.to_string(), format!(
        "estate 'work' does not match the inspected record (expected directory: {}, registered directory: {}); the manifest is kept",
        inspected.directory.display(), registered.directory.display(),
    ));
    assert_eq!(std::fs::read(registered.manifest_path()).unwrap(), registered_before);
    assert_eq!(std::fs::read(inspected.manifest_path()).unwrap(), inspected_before);
    assert!(!registered.directory.join("db.key").exists());
    assert!(!inspected.directory.join("db.key").exists());
}

#[test]
fn declaration_repair_that_leaves_the_declaration_in_place_writes_nothing_and_returns_false() {
    let scratch = crate::test_support::ScratchDir::new("repair-ok-but-present");
    let record = registered_sqlite(&scratch, "work");
    declare(&record, EstateFormatVersion::V1_18, EstateManifestEncryption::Plaintext);
    let before = std::fs::read(record.manifest_path()).unwrap();
    let calls = std::cell::Cell::new(0u32);
    let result = refresh_manifest_with(
        &record,
        &mint_schema_upgrade_admission(),
        1_700_000_000_123,
        |_| { calls.set(calls.get() + 1); Ok(true) },
        || panic!("no backup is resolved when the declaration survives its removal"),
    );
    assert_eq!(repair_reason(result), "the plaintext declaration is still present after its removal",
        "a remover that leaves the declaration in place fails the repair");
    assert_eq!(calls.get(), 1);
    assert_eq!(std::fs::read(record.manifest_path()).unwrap(), before, "estate.json is unchanged");
    assert!(!record.directory.join("db.key").exists(), "no key was made");
    assert!(!record.database_path().exists(), "no database file was made");
}

#[cfg(unix)]
#[test]
fn declaration_repair_fails_closed_on_a_link_or_an_unconfirmed_removal() {
    use std::os::unix::fs::PermissionsExt;
    struct Searchable(std::path::PathBuf);
    impl Drop for Searchable {
        fn drop(&mut self) {
            let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
        }
    }

    let scratch = crate::test_support::ScratchDir::new("repair-ok-but-link");
    let record = registered_sqlite(&scratch, "work");
    declare(&record, EstateFormatVersion::V1_18, EstateManifestEncryption::Plaintext);
    let result = refresh_manifest_with(
        &record,
        &mint_schema_upgrade_admission(),
        1_700_000_000_123,
        |record| {
            std::fs::remove_file(record.manifest_path()).map_err(StepCause::owner_display)?;
            std::os::unix::fs::symlink(record.directory.join("nowhere"), record.manifest_path())
                .map(|()| true).map_err(StepCause::owner_display)
        },
        || panic!("no backup is resolved when a link is left at the manifest path"),
    );
    assert_eq!(repair_reason(result), "the plaintext declaration is still present after its removal",
        "a dangling link at the manifest path fails the repair");
    assert!(!record.directory.join("db.key").exists(), "no key was made");

    let scratch = crate::test_support::ScratchDir::new("repair-ok-unconfirmed");
    let record = registered_sqlite(&scratch, "work");
    declare(&record, EstateFormatVersion::V1_18, EstateManifestEncryption::Plaintext);
    let before = std::fs::read(record.manifest_path()).unwrap();
    let restore = Searchable(record.directory.clone());
    let result = refresh_manifest_with(
        &record,
        &mint_schema_upgrade_admission(),
        1_700_000_000_123,
        |record| {
            std::fs::set_permissions(&record.directory, std::fs::Permissions::from_mode(0o000))
                .map(|()| true).map_err(StepCause::owner_display)
        },
        || panic!("no backup is resolved when the removal cannot be confirmed"),
    );
    drop(restore);
    let reason = repair_reason(result);
    assert!(reason == "the plaintext declaration is still present after its removal"
        || reason.starts_with("the plaintext declaration's removal could not be confirmed: "),
        "an lstat error other than NotFound fails the repair: {reason}");
    assert_eq!(std::fs::read(record.manifest_path()).unwrap(), before, "estate.json is unchanged");
    assert!(!record.directory.join("db.key").exists(), "no key was made");
}

#[test]
fn declaration_repair_clears_plaintext_before_pending_and_refuses_ciphertext() {
    let _guard = crate::test_support::CONFIGURATION_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    let scratch = crate::test_support::ScratchDir::new("repair-file");
    EstateCatalog::set_configuration_directory_override(Some(scratch.join("config")));
    let _reset = crate::test_support::ConfigurationOverrideReset;
    let mut catalog = EstateCatalog::open().unwrap();
    for (name, contents) in [("empty", &b""[..]), ("plaintext", &b"SQLite format 3\0"[..]), ("ciphertext", &[0xA7; 32][..])] {
        let record = registered_sqlite(&scratch, name);
        catalog.register(name, &record.directory, EstateBackend::Sqlite).unwrap();
        declare(&record, EstateFormatVersion::V1_18, EstateManifestEncryption::Plaintext);
        let before = std::fs::read(record.manifest_path()).unwrap();
        std::fs::write(record.database_path(), contents).unwrap();
        let result = refresh_manifest_with(&record, &mint_schema_upgrade_admission(), 1_700_000_000_123,
            clear_plaintext_declaration_before_key, || panic!("no key: {name}"));
        assert_eq!(result.is_err(), name == "ciphertext", "{name}: {result:?}");
        match name {
            "plaintext" => assert!(!record.manifest_path().exists()),
            "ciphertext" => assert_eq!(std::fs::read(record.manifest_path()).unwrap(), before),
            _ => assert_eq!(EstateCatalog::read_manifest(&record).unwrap().encryption, EstateManifestEncryption::Plaintext),
        }
        assert!(!record.directory.join("db.key").exists(), "{name}");
    }
}

#[test]
fn declaration_repair_does_not_fire_outside_its_population() {
    let scratch = crate::test_support::ScratchDir::new("repair-population");
    let backup = || Ok(persistence_kit::InstallKeyBackup::Directory(scratch.join("backup")));
    let pg = EstateRecord::with("pg", scratch.join("pg"), EstateRecordKind::Registered,
        EstateBackend::Postgresql { connection_string: "not a connection string".into() });
    std::fs::create_dir_all(&pg.directory).unwrap();
    declare(&pg, EstateFormatVersion::V1_18, EstateManifestEncryption::Plaintext);
    let transient = EstateRecord::with("tr", scratch.join("tr"), EstateRecordKind::Transient, EstateBackend::Sqlite);
    std::fs::create_dir_all(&transient.directory).unwrap();
    declare(&transient, EstateFormatVersion::V1_18, EstateManifestEncryption::Plaintext);
    let stamped = registered_sqlite(&scratch, "stamped");
    declare(&stamped, EstateFormatVersion::V1_19, EstateManifestEncryption::Plaintext);
    let encrypted = registered_sqlite(&scratch, "encrypted");
    declare(&encrypted, EstateFormatVersion::V1_18, EstateManifestEncryption::Encrypted);
    let bare = registered_sqlite(&scratch, "bare");
    for record in [&pg, &transient, &stamped, &encrypted, &bare] {
        let result = refresh_manifest_with(record, &mint_schema_upgrade_admission(), 1_700_000_000_123, never_removed, backup);
        assert!(result.is_ok(), "{}: {result:?}", record.name);
    }
    assert!(!encrypted.directory.join("db.key").exists(), "encrypted: the refused provision made no key");
    assert_eq!(EstateCatalog::read_manifest(&stamped).unwrap().encryption,
        EstateManifestEncryption::Plaintext, "the 1.19 declaration is kept");
    assert_eq!(EstateCatalog::read_manifest(&encrypted).unwrap().encryption,
        EstateManifestEncryption::Encrypted);
}
