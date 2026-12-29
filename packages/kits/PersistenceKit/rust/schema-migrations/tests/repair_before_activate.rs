// codechi:test zit
use crate::support::{file_bytes, sqlite_old_layout, sqlite_raw, ScratchDir};
use persistence_kit::{BackendConfiguration, EstateConfiguration, InstallKeyBackup, SqliteStorage, StorageError};
use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, repair_audit_chronology, SchemaMigrationError};
use rusqlite::config::DbConfig;
use uuid::Uuid;

#[test]
fn repair_refuses_before_activate() {
    for journal in ["DELETE", "WAL"] {
        let scratch = ScratchDir::new("repair_activation");
        let path = scratch.file();
        sqlite_old_layout(&path);
        let conn = sqlite_raw(&path);
        conn.execute_batch(&format!("PRAGMA journal_mode={journal}")).unwrap();
        if journal == "WAL" {
            conn.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true).unwrap();
            conn.execute("UPDATE _storagekit_audit SET actor='wal'", []).unwrap();
        }
        drop(conn);
        let before = file_bytes(&path);
        assert_eq!(before.1.is_some(), journal == "WAL");
        let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
            path: path.clone(), busy_timeout_secs: 5.0,
        }).with_install_key_backup(InstallKeyBackup::Directory(scratch.path().join("backup")));
        let storage = SqliteStorage::admit(config).unwrap().unwrap();
        let result = repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), 1_767_225_600_000);
        assert!(matches!(result, Err(SchemaMigrationError::Storage(StorageError::BackendError { underlying }))
            if underlying.contains("admitted storage is not activated")));
        drop(storage);
        assert_eq!(file_bytes(&path), before);
    }
}
