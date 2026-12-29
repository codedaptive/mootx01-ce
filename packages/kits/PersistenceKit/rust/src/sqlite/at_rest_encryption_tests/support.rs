//! Storage fixtures for the at-rest encryption tests: the drawers schema and the keyed opens.

use super::*;

/// Minimal drawers-shaped schema.
pub(super) fn drawers_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(
        "enc-test",
        1,
        vec![TableDeclaration::new(
            "drawers",
            vec![
                ColumnDeclaration::text("id"),
                ColumnDeclaration::text("content"),
                // Content-derived summary; protected on drawers alongside content.
                ColumnDeclaration::text("subject").nullable(),
                // keyID is nullable: NULL for plaintext rows, UUID string for encrypted rows.
                ColumnDeclaration::text("keyID").nullable(),
            ],
            vec!["id".to_string()],
        )],
    )
}

pub(super) fn make_storage_with_encryption(config: EstateEncryptionConfig) -> crate::test_scratch::Scratched<SqliteStorage> {
    let scratch = crate::test_scratch::ScratchDir::new("enc_wiring");
    let path = scratch.path().join("estate.sqlite");
    let mut estate = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    );
    estate.encryption_config = config;
    let storage = SqliteStorage::new(estate).expect("open sqlite");
    storage.open(&drawers_schema()).expect("open schema");
    crate::test_scratch::Scratched::new(storage, scratch)
}

pub(super) fn make_storage_at_path(path: &str, encryption: EstateEncryptionConfig) -> SqliteStorage {
    // A keyed open keeps the install key's backup record beside the
    // estate, inside the test's scratch directory, never in `$HOME`.
    let backup_folder = std::path::Path::new(path)
        .parent()
        .expect("an estate path inside a scratch directory")
        .join("key-backup");
    let mut estate = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string(),
            busy_timeout_secs: 5.0,
        },
    )
    .with_install_key_backup(crate::InstallKeyBackup::Directory(backup_folder));
    estate.encryption_config = encryption;
    let storage = SqliteStorage::new(estate).expect("open sqlite at path");
    storage.open(&drawers_schema()).expect("open schema at path");
    storage
}
