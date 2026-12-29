use std::sync::Arc;

use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit_migrations::{upgrade_storage, MigrationChainError};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};

use crate::scratch::ScratchDir;

#[test]
fn upgrade_storage_without_admission_leaves_sqlite_bytes_unchanged() {
    let dir = ScratchDir::new("upgrade-not-admitted");
    let path = dir.join("estate.sqlite");
    let wal = dir.join("estate.sqlite-wal");
    let config = EstateConfiguration::new(uuid::Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: path.to_string_lossy().into_owned(), busy_timeout_secs: 5.0,
    });
    let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).unwrap());
    EstateFormatStore::new(Arc::clone(&storage)).stamp(EstateFormatVersion::V1_18, 0).unwrap();
    let read_wal = || match std::fs::read(&wal) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => panic!("cannot read WAL: {error}"),
    };
    let before = (std::fs::read(&path).unwrap(), read_wal());
    let error = upgrade_storage(&storage, None).unwrap_err();
    assert!(matches!(error, MigrationChainError::NotAdmitted(_)));
    assert!(error.to_string().contains("mootx01 upgrade"));
    assert_eq!((std::fs::read(&path).unwrap(), read_wal()), before);
}
