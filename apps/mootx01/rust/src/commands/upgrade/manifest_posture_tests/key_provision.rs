// codechi:test rit
use super::*;

#[test]
fn an_empty_registered_estate_gets_its_key_before_the_encrypted_manifest() {
    use crate::test_support::ScratchDir;
    use genius_locus_kit::EstateBackend;
    let scratch = ScratchDir::new("mootx01-refresh-key-empty");
    let record = EstateRecord::with(
        "keyed",
        scratch.join("keyed"),
        EstateRecordKind::Registered,
        EstateBackend::Sqlite,
    );
    std::fs::create_dir_all(&record.directory).unwrap();
    std::fs::write(record.database_path(), b"").unwrap();
    let backup = persistence_kit::InstallKeyBackup::Directory(scratch.join("backup"));
    refresh_manifest_with(&record, &mint_schema_upgrade_admission(), 1_700_000_000_123, never_removed, || Ok(backup)).unwrap();
    assert!(record.directory.join("db.key").is_file(), "the key is provided beside the estate");
    assert_eq!(
        EstateCatalog::read_manifest(&record).unwrap().encryption,
        EstateManifestEncryption::Encrypted
    );
}

#[test]
fn a_failed_key_provision_refuses_the_encrypted_manifest_write() {
    use crate::test_support::ScratchDir;
    use genius_locus_kit::EstateBackend;
    let scratch = ScratchDir::new("mootx01-refresh-key-refused");
    let record = EstateRecord::with(
        "keyed",
        scratch.join("keyed"),
        EstateRecordKind::Registered,
        EstateBackend::Sqlite,
    );
    std::fs::create_dir_all(&record.directory).unwrap();
    std::fs::write(record.database_path(), b"").unwrap();
    let blocker = scratch.join("blocker");
    std::fs::write(&blocker, b"not a folder").unwrap();
    let backup = persistence_kit::InstallKeyBackup::Directory(blocker);
    let result = refresh_manifest_with(&record, &mint_schema_upgrade_admission(), 1_700_000_000_123, never_removed, || Ok(backup));
    assert!(result.is_ok(), "a failed provision does not fail the step (S-193 item 3): {result:?}");
    assert!(!record.directory.join("db.key").exists(), "no key file was made");
    assert!(!record.manifest_path().exists(), "no manifest was written");
}

#[test]
fn a_ciphertext_estate_refresh_leaves_its_key_and_backup_record_as_found() {
    use crate::test_support::ScratchDir;
    use genius_locus_kit::EstateBackend;
    let scratch = ScratchDir::new("mootx01-refresh-key-ciphertext");
    let record = EstateRecord::with(
        "keyed",
        scratch.join("keyed"),
        EstateRecordKind::Registered,
        EstateBackend::Sqlite,
    );
    std::fs::create_dir_all(&record.directory).unwrap();
    std::fs::write(record.database_path(), b"ciphertext bytes, not a SQLite header").unwrap();
    let key = [7u8; 32];
    let key_path = record.directory.join("db.key");
    std::fs::write(&key_path, key).unwrap();
    let backup_folder = scratch.join("backup");
    std::fs::create_dir_all(&backup_folder).unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        std::fs::set_permissions(&key_path, std::fs::Permissions::from_mode(0o600)).unwrap();
        std::fs::set_permissions(&backup_folder, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    let backup = persistence_kit::InstallKeyBackup::Directory(backup_folder.clone());
    refresh_manifest_with(&record, &mint_schema_upgrade_admission(), 1_700_000_000_123, never_removed, || Ok(backup)).unwrap();
    assert_eq!(std::fs::read(&key_path).unwrap(), key.to_vec(), "the key file is unchanged");
    assert_eq!(
        std::fs::read_dir(&backup_folder).unwrap().count(),
        0,
        "the backup folder holds no record"
    );
}

#[test]
fn a_transient_empty_estate_refresh_provides_no_key() {
    use crate::test_support::ScratchDir;
    use genius_locus_kit::EstateBackend;
    let scratch = ScratchDir::new("mootx01-refresh-key-transient");
    let record = EstateRecord::with(
        "transient",
        scratch.join("transient"),
        EstateRecordKind::Transient,
        EstateBackend::Sqlite,
    );
    std::fs::create_dir_all(&record.directory).unwrap();
    std::fs::write(record.database_path(), b"").unwrap();
    let calls = std::cell::Cell::new(0u32);
    refresh_manifest_with(&record, &mint_schema_upgrade_admission(), 1_700_000_000_123, never_removed, || {
        calls.set(calls.get() + 1);
        Err(StepCause::refused("a transient estate is never asked for a key"))
    }).unwrap();
    assert_eq!(calls.get(), 0, "a transient estate is never asked for a key");
    assert!(!record.directory.join("db.key").exists(), "no key file was made");
    assert_eq!(
        EstateCatalog::read_manifest(&record).unwrap().encryption,
        EstateManifestEncryption::Off,
        "GeniusLocusKit records off for a transient estate with no encrypted declaration"
    );
}

#[test]
fn upgrade_absent_transient_provides_no_key() {
    use crate::test_support::ScratchDir;
    use genius_locus_kit::EstateBackend;
    let scratch = ScratchDir::new("mootx01-refresh-key-absent-transient");
    let record = EstateRecord::with(
        "absent-transient",
        scratch.join("absent-transient"),
        EstateRecordKind::Transient,
        EstateBackend::Sqlite,
    );
    std::fs::create_dir_all(&record.directory).unwrap();
    assert!(!record.database_path().exists(), "the database file is absent");
    let calls = std::cell::Cell::new(0u32);
    refresh_manifest_with(&record, &mint_schema_upgrade_admission(), 1_700_000_000_123, never_removed, || {
        calls.set(calls.get() + 1);
        Err(StepCause::refused("a transient estate is never asked for a key"))
    }).unwrap();
    assert_eq!(calls.get(), 0, "a transient estate is never asked for a key");
    assert!(!record.directory.join("db.key").exists(), "no key file was made");
    assert_eq!(
        EstateCatalog::read_manifest(&record).unwrap().encryption,
        EstateManifestEncryption::Off,
        "GeniusLocusKit records off for a transient estate with no encrypted declaration"
    );
}
