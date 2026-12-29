//! `provision_database` resolves the estate's posture and restores a missing
//! install key from the backup it is given, so a test's key custody stays in its
//! scratch folder, never the platform default.
//!
//! Integration group: it opens a real SQLite estate in a scratch directory.

// Keep the test program's native SQLCipher dependency explicit, as tests/main.rs
// does (packages/libs/SQLCipher/AGENTS.md, Swift and Rust mapping).
extern crate sqlcipher;

use genius_locus_kit::estate_format::EstateFormatVersion;
use genius_locus_kit::{
    EstateBackend, EstateCatalog, EstateManifest, EstateManifestEncryption, EstateRecord, EstateRecordKind,
};
use genius_locus_kit_migrations::{composite_schema_version, iso8601_utc};
use mootx01_cli::commands::db::provision_database;
use persistence_kit::{create_install_key, InstallKeyBackup, INSTALL_KEY_FILE};

/// Provisioning restores a missing install key from the scratch backup the caller
/// names, not from the platform default.
#[test]
fn provisioning_restores_the_key_from_the_backup_it_is_given() {
    let scratch = tempfile::tempdir().unwrap();
    let backup = InstallKeyBackup::Directory(scratch.path().join("key-backup"));
    let record = EstateRecord::with("work", scratch.path().join("work"), EstateRecordKind::Registered, EstateBackend::Sqlite);
    std::fs::create_dir_all(&record.directory).unwrap();
    create_install_key(&record.directory, &backup).unwrap();
    let key_path = record.directory.join(INSTALL_KEY_FILE);
    let key = std::fs::read(&key_path).unwrap();
    assert_eq!(key.len(), 32);
    std::fs::remove_file(&key_path).unwrap();

    let manifest = EstateManifest::new(
        &record.name,
        composite_schema_version(),
        EstateFormatVersion::CURRENT,
        EstateManifestEncryption::Encrypted,
        iso8601_utc(0),
    );
    EstateCatalog::write_manifest(&manifest, &record).unwrap();

    provision_database(&record, 0, Some(&backup))
        .unwrap_or_else(|error| panic!("provisioning failed: {error}"));
    assert!(key_path.is_file(), "the install key was restored");
    assert_eq!(std::fs::read(&key_path).unwrap(), key);
    assert!(record.database_path().is_file(), "the database was provisioned");
}
