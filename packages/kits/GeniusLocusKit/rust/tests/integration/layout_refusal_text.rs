use std::path::{Path, PathBuf};
use std::sync::Arc;

use genius_locus_kit::estate_database_classifier::{classify, classify_existing_sqlite};
use genius_locus_kit::estate_format::{
    EstateFormatError, EstateFormatStore, EstateFormatVersion, MigrationRequiredCause,
};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};

use crate::scratch::ScratchDir;

fn storage(path: &Path) -> Arc<dyn Storage> {
    Arc::new(SqliteStorage::new(EstateConfiguration::new(
        uuid::Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.display().to_string(),
            busy_timeout_secs: 5.0,
        },
    )).unwrap())
}

fn fixture(unstamped: bool) -> (ScratchDir, PathBuf) {
    let scratch = ScratchDir::new("layout-refusal-text");
    let path = scratch.join("estate.sqlite");
    {
        let store = EstateFormatStore::new(storage(&path));
        store.stamp(EstateFormatVersion::CURRENT, 100).unwrap();
    }
    {
        let connection = rusqlite::Connection::open(&path).unwrap();
        if unstamped {
            assert_eq!(connection.execute("DELETE FROM glk_estate_format", []).unwrap(), 1);
            assert_eq!(connection.execute(
                "DELETE FROM _storagekit_migrations WHERE kit_id = 'GLKEstateFormat'", [],
            ).unwrap(), 1);
        } else {
            assert_eq!(connection.execute(
                "DELETE FROM _storagekit_migrations WHERE kit_id = 'persistence-kit-layout'", [],
            ).unwrap(), 1);
        }
    }
    (scratch, path)
}

fn bytes(path: &Path) -> (Vec<u8>, Option<Vec<u8>>) {
    let wal = PathBuf::from(format!("{}-wal", path.display()));
    let wal = match std::fs::read(wal) {
        Ok(bytes) => Some(bytes),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
        Err(error) => panic!("cannot read WAL: {error}"),
    };
    (std::fs::read(path).unwrap(), wal)
}

#[test]
fn layout_refusal_leaves_bytes_unchanged() {
    for operation in 0..3 {
        let (_scratch, path) = fixture(false);
        let storage = storage(&path);
        let before = bytes(&path);
        let error = match operation {
            0 => EstateFormatStore::new(storage.clone()).require_current().unwrap_err(),
            1 => classify_existing_sqlite(storage.as_ref()).unwrap_err(),
            _ => classify(storage.as_ref()).unwrap_err(),
        };
        assert_eq!(error, EstateFormatError::MigrationRequired {
            current: EstateFormatVersion::CURRENT,
            cause: MigrationRequiredCause::StorageLayout { stored: 0, required: 1 },
        }, "operation {operation}");
        let EstateFormatError::MigrationRequired { cause, .. } = error else { unreachable!() };
        assert_eq!(cause.to_string(), "estate storage layout requires migration: persistence-kit-layout at 0, current 1; run mootx01 upgrade with the estate stopped");
        assert_eq!(bytes(&path), before, "operation {operation}");
    }
}

#[test]
fn unstamped_refusal() {
    let (_scratch, path) = fixture(true);
    let error = EstateFormatStore::new(storage(&path)).require_current().unwrap_err();
    assert_eq!(error, EstateFormatError::MigrationRequired {
        current: EstateFormatVersion::CURRENT,
        cause: MigrationRequiredCause::Unstamped,
    });
    let EstateFormatError::MigrationRequired { cause, .. } = error else { unreachable!() };
    assert_eq!(cause.to_string(), "estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped");
}
