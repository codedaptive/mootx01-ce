// codechi:test rit
use super::*;

#[test]
fn create_registered_writes_manifest_mints_key_and_registers() {
    let s = configuration("create-registered");
    make(&s, "work", false, 1_788_825_600_000).unwrap();
    let catalog = EstateCatalog::open().unwrap();
    let record = catalog.record_named("work").expect("registered");
    assert_eq!(record.directory, s.dir.join("databases").join("work"));
    let manifest = EstateCatalog::read_manifest(record).unwrap();
    assert_eq!(manifest.encryption, EstateManifestEncryption::Encrypted);
    assert_eq!(manifest.created, "2026-09-08T00:00:00Z");
    assert!(record.directory.join(INSTALL_KEY_FILE).exists(), "default create mints db.key");
    assert!(record.database_path().is_file(), "database exists at provision");
    let bytes = std::fs::read(record.database_path()).unwrap();
    assert!(!bytes.starts_with(b"SQLite format 3"), "registered database is encrypted");
    assert_eq!(catalog.active().name, "default", "create does not activate");
}

#[test]
fn fresh_create_is_admitted_for_semantic_recall() {
    let s = configuration("fresh-semantic-admission");
    let directory = s.dir.join("fresh");
    make(&s, &directory.display().to_string(), true, 0).unwrap();
    let database = directory.join("estate.sqlite");
    let store = SqliteDrawerStore::from_path(&database.display().to_string(), 0, None, 5.0).unwrap();
    assert_eq!(store.get_meta("embedding_provider").unwrap().as_deref(), Some("encoder"));
    let storage = store.storage().unwrap();
    EstateFormatStore::new(std::sync::Arc::clone(&storage)).require_current().unwrap();
    let schema = genius_locus_kit::hydration::composite_schema();
    assert_eq!(storage.current_schema_version_for(&schema.kit_id).unwrap(), schema.version);
    for table in ["derivation_results", "fact_derivation_bindings", "corpus_wing_lexicon_payload",
        "kg_fact_canonical_values", "model_provider_registrations"] {
        storage.row_store().count(table, None).unwrap();
    }
    drop(storage);
    drop(store);
    let registry = aria_mcp::estate_registry::EstateRegistry::new_sqlite_for_maintenance_with_report_at(
        &database.display().to_string(), "aria-mcp-default", 1_700_000_000_123).unwrap().0;
    drop(registry);
}

#[test]
fn create_no_encrypt_records_plaintext_and_mints_no_key() {
    let s = configuration("create-plaintext");
    make(&s, "work", true, 0).unwrap();
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    assert_eq!(EstateCatalog::read_manifest(&record).unwrap().encryption, EstateManifestEncryption::Plaintext);
    assert!(!record.directory.join(INSTALL_KEY_FILE).exists(), "--no-encrypt mints no key");
    drop(s);
}

/// A plaintext create provides no key, so it never asks for the backup
/// location. The resolver here fails the way an unset HOME does (K-9), and
/// the create still succeeds and records a plaintext estate with no backup
/// record.
#[test]
fn create_no_encrypt_needs_no_backup_location() {
    let s = configuration("create-plaintext-no-home");
    let data_dir = EstateCatalog::configuration_directory();
    create("work", true, 0, &data_dir, || Err("HOME is not set".to_string()), TierEntry::Sealed, &mut io::sink())
        .expect("a plaintext create does not resolve the backup location");
    let record = EstateCatalog::open().unwrap().record_named("work").unwrap().clone();
    assert_eq!(EstateCatalog::read_manifest(&record).unwrap().encryption, EstateManifestEncryption::Plaintext);
    assert_eq!(backup_entries(&s), 0, "no key was provided, so no backup record exists");
}

/// An encrypted create needs the backup location to provide its key. When
/// the location cannot be resolved, the create refuses with that reason and
/// creates no estate directory, key or backup record: the resolution comes
/// before the estate directory is made (K-9).
#[test]
fn create_encrypted_without_a_backup_location_refuses_and_creates_nothing() {
    let s = configuration("create-encrypted-no-home");
    let data_dir = EstateCatalog::configuration_directory();
    let err = create("work", false, 0, &data_dir, || Err("HOME is not set".to_string()), TierEntry::Sealed, &mut io::sink())
        .unwrap_err();
    assert!(err.contains("HOME is not set"), "{err}");
    assert!(!s.dir.join("databases").join("work").exists(), "no estate directory is made");
    assert_eq!(backup_entries(&s), 0, "no backup record is written");
    assert!(EstateCatalog::open().unwrap().record_named("work").is_none(), "nothing was registered");
}

#[test]
fn create_pathname_requires_no_encrypt_and_stays_unregistered() {
    let s = configuration("create-transient");
    let elsewhere = s.dir.join("elsewhere");
    std::fs::create_dir_all(&elsewhere).unwrap();
    let value = format!("{}/scratch", elsewhere.display());
    let err = make(&s, &value, false, 0).unwrap_err();
    assert!(err.contains("only a registered estate can be encrypted"), "{err}");
    assert!(!elsewhere.join("scratch").exists(), "nothing created on refusal");

    make(&s, &value, true, 0).unwrap();
    let record = EstateRecord::with("scratch", elsewhere.join("scratch"), EstateRecordKind::Transient, EstateBackend::Sqlite);
    assert!(record.manifest_path().is_file());
    assert!(record.database_path().is_file(), "database exists before first serve");
    let store = SqliteDrawerStore::from_path(&record.database_path().to_string_lossy(), 0, None, 5.0).unwrap();
    assert_eq!(EstateFormatStore::new(store.storage().unwrap()).read_if_present().unwrap(), Some(EstateFormatVersion::CURRENT));
    assert!(EstateCatalog::open().unwrap().record_named("scratch").is_none(), "pathname stays unregistered");
}

#[test]
fn provisioning_keeps_an_existing_estates_format_and_manifest() {
    let s = configuration("provision-existing");
    let record = EstateRecord::with("scratch", s.dir.join("scratch"), EstateRecordKind::Transient, EstateBackend::Sqlite);
    provision_database(&record, 0, Some(&s.backup())).unwrap();
    let manifest = std::fs::read(record.manifest_path()).unwrap();
    let store = SqliteDrawerStore::from_path(&record.database_path().to_string_lossy(), 0, None, 5.0).unwrap();
    let format = EstateFormatStore::new(store.storage().unwrap());
    format.stamp(EstateFormatVersion::V1_8, 0).unwrap();
    provision_database(&record, 1000, Some(&s.backup())).unwrap();
    assert_eq!(format.read_if_present().unwrap(), Some(EstateFormatVersion::V1_8));
    assert_eq!(std::fs::read(record.manifest_path()).unwrap(), manifest);
}

#[test]
fn create_refuses_duplicate_name_and_existing_directory() {
    let s = configuration("create-dup");
    make(&s, "work", true, 0).unwrap();
    assert!(make(&s, "work", true, 0).unwrap_err().contains("already registered"));
    std::fs::create_dir_all(s.dir.join("databases").join("other")).unwrap();
    assert!(make(&s, "other", true, 0).unwrap_err().contains("already exists"));
}
