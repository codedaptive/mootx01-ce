use super::*;

#[test]
fn admission_is_required_before_any_effect() {
    let dir = ScratchDir::new("flat-admission");
    let record = record(&dir);
    write(&dir, &["estate.sqlite"]);
    fs::write(dir.join("db.key"), [0x41; 32]).unwrap();
    assert!(matches!(FlatLayoutMigration::run(&dir, &record, None),
        Err(FlatLayoutMigrationError::NotAdmitted(_))));
    assert_eq!(fs::read(dir.join("estate.sqlite")).unwrap(), b"estate.sqlite");
    assert_eq!(fs::read(dir.join("db.key")).unwrap(), [0x41; 32]);
    assert!(!record.directory.exists());
}

#[test]
fn clean_directory_is_not_pending_and_run_does_nothing() {
    let dir = ScratchDir::new("flat-clean");
    let record = record(&dir);
    assert!(!FlatLayoutMigration::pending(&dir));
    assert!(!FlatLayoutMigration::pending_for_record(&dir, &record));
    assert_eq!(FlatLayoutMigration::run(&dir, &record, Some(&mint_schema_upgrade_admission())).unwrap(),
        FlatLayoutOutcome::NothingToMove);
    assert!(!record.directory.exists());
}

#[test]
fn full_set_moves_in_order_and_is_idempotent() {
    let dir = ScratchDir::new("flat-full");
    let record = record(&dir);
    let names = ["estate.queue.sqlite", "estate.queue.sqlite-wal", "estate.queue.sqlite-shm",
        "estate.vectors.vec", "encode.drain.lease", "estate.json", "estate.pid", "no-encrypt",
        "estate.sqlite-wal", "estate.sqlite-shm", "estate.sqlite"];
    write(&dir, &names);
    write(&dir, &["daemon.port"]);
    assert!(FlatLayoutMigration::pending(&dir));
    assert!(FlatLayoutMigration::pending_for_record(&dir, &record));
    assert_eq!(FlatLayoutMigration::MOVE_ORDER, names);
    assert_eq!(FlatLayoutMigration::run(&dir, &record, Some(&mint_schema_upgrade_admission())).unwrap(),
        FlatLayoutOutcome::Moved { files: names.iter().map(|s| s.to_string()).collect() });
    for name in names {
        assert_eq!(fs::read(record.directory.join(name)).unwrap(), name.as_bytes());
        assert!(!dir.join(name).exists());
    }
    assert_eq!(fs::read(dir.join("daemon.port")).unwrap(), b"daemon.port");
    assert!(!record.directory.join("db.key").exists());
    assert!(!dir.join("db.key").exists());
    assert!(!FlatLayoutMigration::pending(&dir));
    assert_eq!(FlatLayoutMigration::run(&dir, &record, Some(&mint_schema_upgrade_admission())).unwrap(),
        FlatLayoutOutcome::NothingToMove);
}

rows!(partial_set_and_interrupted_move_resume;
    partial_set: (false, vec!["estate.vectors.vec", "estate.sqlite"]),
    interrupted_move: (true, vec!["estate.sqlite-wal", "estate.sqlite"]),
);

fn partial_set_and_interrupted_move_resume((already, expected): (bool, Vec<&str>)) {
    {
        let dir = ScratchDir::new("flat-partial");
        let record = record(&dir);
        if already {
            write(&dir, &["estate.sqlite", "estate.sqlite-wal"]);
            write(&record.directory, &["estate.vectors.vec", "estate.queue.sqlite"]);
        } else {
            write(&dir, &["estate.sqlite", "estate.vectors.vec"]);
        }
        assert_eq!(FlatLayoutMigration::run(&dir, &record, Some(&mint_schema_upgrade_admission())).unwrap(),
            FlatLayoutOutcome::Moved { files: expected.iter().map(|s| s.to_string()).collect() });
        assert_eq!(fs::read(record.database_path()).unwrap(), b"estate.sqlite");
        assert_eq!(fs::read(record.vectors_path()).unwrap(), b"estate.vectors.vec");
        assert!(!dir.join("estate.sqlite").exists());
        if already {
            assert_eq!(fs::read(record.queue_path()).unwrap(), b"estate.queue.sqlite");
            assert_eq!(fs::read(record.database_wal_path()).unwrap(), b"estate.sqlite-wal");
        } else {
            assert!(!record.database_wal_path().exists());
        }
    }
}

#[test]
fn plaintext_flat_estate_with_destination_database_and_key_refuses() {
    let dir = ScratchDir::new("flat-plaintext-destination-database-and-key");
    let record = record(&dir);
    write(&dir, &["estate.sqlite"]);
    write(&record.directory, &["estate.sqlite"]);
    fs::write(record.directory.join("db.key"), [0x42; 32]).unwrap();
    assert_eq!(FlatLayoutMigration::run(&dir, &record, Some(&mint_schema_upgrade_admission())),
        Ok(FlatLayoutOutcome::Refused { flat: dir.join("estate.sqlite"), catalog: record.database_path() }));
    assert_eq!(fs::read(dir.join("estate.sqlite")).unwrap(), b"estate.sqlite");
    assert_eq!(fs::read(record.database_path()).unwrap(), b"estate.sqlite");
    assert_eq!(fs::read(record.directory.join("db.key")).unwrap(), [0x42; 32]);
    assert!(!dir.join("db.key").exists());
}

#[test]
fn both_databases_refuse_without_moving_the_key_or_files() {
    let dir = ScratchDir::new("flat-refused");
    let record = record(&dir);
    write(&dir, &["estate.sqlite", "estate.vectors.vec"]);
    write(&record.directory, &["estate.sqlite"]);
    fs::write(dir.join("db.key"), [0x41; 32]).unwrap();
    assert_eq!(FlatLayoutMigration::run(&dir, &record, Some(&mint_schema_upgrade_admission())).unwrap(),
        FlatLayoutOutcome::Refused { flat: dir.join("estate.sqlite"), catalog: record.database_path() });
    assert_eq!(fs::read(dir.join("db.key")).unwrap(), [0x41; 32]);
    assert_eq!(fs::read(dir.join("estate.vectors.vec")).unwrap(), b"estate.vectors.vec");
    assert_eq!(fs::read(record.database_path()).unwrap(), b"estate.sqlite");
    assert!(!record.vectors_path().exists());
    assert!(FlatLayoutMigration::pending_for_record(&dir, &record));
}

rows!(non_default_and_transient_records_are_not_targets;
    non_default_record_is_not_target: false,
    transient_record_is_not_target: true,
);

fn non_default_and_transient_records_are_not_targets(transient: bool) {
    let dir = ScratchDir::new("flat-other");
    write(&dir, &["estate.sqlite"]);
    let record = if transient {
        EstateRecord::with("default", dir.join("elsewhere/default"), EstateRecordKind::Transient, EstateBackend::Sqlite)
    } else {
        EstateRecord::new("research", dir.join("databases/research"))
    };
    assert!(!FlatLayoutMigration::pending_for_record(&dir, &record));
    assert_eq!(FlatLayoutMigration::run(&dir, &record, Some(&mint_schema_upgrade_admission())).unwrap(),
        FlatLayoutOutcome::NothingToMove);
    assert!(!record.directory.exists());
    assert_eq!(fs::read(dir.join("estate.sqlite")).unwrap(), b"estate.sqlite");
}

rows!(key_moves_with_flat_estate_and_existing_destination_key_is_preserved;
    key_moves_with_flat_estate: (true, None),
    existing_destination_key_is_preserved: (true, Some(0x41)),
    plaintext_flat_estate_keeps_leftover_destination_key: (false, Some(0x42)),
);

fn key_moves_with_flat_estate_and_existing_destination_key_is_preserved((encrypted, destination_key): (bool, Option<u8>)) {
    let dir = ScratchDir::new("flat-key");
    let record = record(&dir);
    if encrypted {
        encrypted_flat_estate(&dir);
    } else {
        write(&dir, &["estate.sqlite"]);
    }
    let database = fs::read(dir.join("estate.sqlite")).unwrap();
    if encrypted {
        assert!(database.len() >= 16);
        assert!(!database.starts_with(b"SQLite format 3\0"));
    } else {
        assert_eq!(database, b"estate.sqlite");
    }
    if let Some(key) = destination_key {
        fs::create_dir_all(&record.directory).unwrap();
        fs::write(record.directory.join("db.key"), [key; 32]).unwrap();
    }
    assert_eq!(FlatLayoutMigration::run(&dir, &record, Some(&mint_schema_upgrade_admission())).unwrap(),
        FlatLayoutOutcome::Moved { files: vec!["estate.sqlite".into()] });
    assert_eq!(fs::read(record.database_path()).unwrap(), database);
    if encrypted {
        assert_eq!(fs::read(record.directory.join("db.key")).unwrap(), [0x41; 32]);
    } else {
        assert_eq!(fs::read(record.directory.join("db.key")).unwrap(), [0x42; 32]);
    }
    if encrypted && destination_key.is_some() {
        assert_eq!(fs::read(dir.join("db.key")).unwrap(), [0x41; 32]);
    } else {
        assert!(!dir.join("db.key").exists());
    }
}

#[test]
fn different_destination_key_refuses_before_any_file_moves() {
    let dir = ScratchDir::new("flat-key-different");
    let record = record(&dir);
    write(&dir, &["estate.sqlite", "estate.vectors.vec"]);
    fs::write(dir.join("db.key"), [0x41; 32]).unwrap();
    fs::create_dir_all(&record.directory).unwrap();
    fs::write(record.directory.join("db.key"), [0x42; 32]).unwrap();
    assert_eq!(FlatLayoutMigration::run(&dir, &record, Some(&mint_schema_upgrade_admission())),
        Ok(FlatLayoutOutcome::RefusedKeyConflict { destination: record.database_path() }));
    assert_flat_estate_stayed(&dir, &record);
    assert_eq!(fs::read(record.directory.join("db.key")).unwrap(), [0x42; 32]);
    assert_eq!(fs::read_dir(&record.directory).unwrap().map(|entry| entry.unwrap().file_name()).collect::<Vec<_>>(),
        vec![std::ffi::OsString::from("db.key")]);
}

#[cfg(unix)]
#[test]
fn failing_key_step_moves_nothing() {
    use std::os::unix::fs::PermissionsExt;

    struct RestoreMode(std::path::PathBuf);
    impl Drop for RestoreMode {
        fn drop(&mut self) {
            let _ = fs::set_permissions(&self.0, fs::Permissions::from_mode(0o755));
        }
    }

    let dir = ScratchDir::new("flat-key-fails");
    let record = record(&dir);
    write(&dir, &["estate.sqlite", "estate.vectors.vec"]);
    fs::write(dir.join("db.key"), [0x41; 32]).unwrap();
    fs::create_dir_all(&record.directory).unwrap();
    let _restore = RestoreMode(record.directory.clone());
    fs::set_permissions(&record.directory, fs::Permissions::from_mode(0o555)).unwrap();
    match FlatLayoutMigration::run(&dir, &record, Some(&mint_schema_upgrade_admission())) {
        Err(FlatLayoutMigrationError::Io { path, .. }) => assert_eq!(path, dir.join("db.key")),
        other => panic!("expected the key move to fail, got {other:?}"),
    }
    assert_flat_estate_stayed(&dir, &record);
    assert!(!record.directory.join("db.key").exists());
}

fn assert_flat_estate_stayed(dir: &Path, record: &EstateRecord) {
    assert_eq!(fs::read(dir.join("db.key")).unwrap(), [0x41; 32]);
    assert_eq!(fs::read(dir.join("estate.sqlite")).unwrap(), b"estate.sqlite");
    assert_eq!(fs::read(dir.join("estate.vectors.vec")).unwrap(), b"estate.vectors.vec");
    assert!(!record.database_path().exists());
    assert!(!record.vectors_path().exists());
}

#[test]
fn key_moves_before_the_database_when_a_sidecar_move_fails() {
    let dir = ScratchDir::new("flat-key-first");
    let record = record(&dir);
    write(&dir, &["estate.sqlite"]);
    fs::write(dir.join("db.key"), [0x41; 32]).unwrap();
    fs::create_dir(dir.join("estate.queue.sqlite")).unwrap();
    write(&record.directory, &["estate.queue.sqlite"]);
    assert!(matches!(FlatLayoutMigration::run(&dir, &record, Some(&mint_schema_upgrade_admission())),
        Err(FlatLayoutMigrationError::Io { .. })));
    assert_eq!(fs::read(record.directory.join("db.key")).unwrap(), [0x41; 32]);
    assert!(!dir.join("db.key").exists());
    assert_eq!(fs::read(dir.join("estate.sqlite")).unwrap(), b"estate.sqlite");
    assert!(!record.database_path().exists());
}

#[test]
fn catalog_open_refuses_before_move_and_succeeds_afterward() {
    let dir = ScratchDir::new("flat-catalog");
    let record = record(&dir);
    write(&dir, &["estate.sqlite"]);
    EstateCatalog::set_configuration_directory_override(Some(dir.path().to_path_buf()));
    assert_eq!(EstateCatalog::open().unwrap_err(), EstateCatalogError::MigrationRequired { flat: dir.join("estate.sqlite") });
    assert_eq!(FlatLayoutMigration::run(&dir, &record, Some(&mint_schema_upgrade_admission())).unwrap(),
        FlatLayoutOutcome::Moved { files: vec!["estate.sqlite".into()] });
    assert_eq!(EstateCatalog::open().unwrap().active(), &record);
    EstateCatalog::set_configuration_directory_override(None);
}

