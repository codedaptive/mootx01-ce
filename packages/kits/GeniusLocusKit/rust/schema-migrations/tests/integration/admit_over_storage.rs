use std::sync::Arc;

use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit_migrations::{admit_migration_chain, StampAdmission};
#[cfg(feature = "migration-v1-0-to-v1-1")]
use genius_locus_kit_migrations::{upgrade_storage, MigrationChainError};
use persistence_kit::{BackendConfiguration, EstateConfiguration, SqliteStorage, Storage};

use crate::scratch::ScratchDir;

#[test]
fn online_admission_passes_only_a_current_estate_and_writes_nothing() {
    use EstateFormatVersion as Version;
    for (name, stamp, older_layout, refusal) in [
        ("current", Some(Version::V1_19), false, None),
        ("unstamped", None, false, Some(
            "estate is initialized but carries no format stamp; run mootx01 upgrade with the estate stopped")),
        ("older stamp", Some(Version::V1_18), false, Some(
            "estate format 1.18 requires migration to 1.19; run mootx01 upgrade with the estate stopped")),
        ("newer stamp", Some(Version { major: 9, minor: 0 }), false, Some(
            "estate format 9.0 is newer than this GLK 1.19 runtime")),
        ("older layout", Some(Version::V1_19), true, Some(
            "estate storage layout requires migration: persistence-kit-layout at 0, current 1; run mootx01 upgrade with the estate stopped")),
    ] {
        let dir = ScratchDir::new("online-admission");
        let path = dir.join("estate.sqlite");
        let wal = dir.join("estate.sqlite-wal");
        let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(EstateConfiguration::new(
            uuid::Uuid::new_v4(),
            BackendConfiguration::Sqlite { path: dir.file("estate.sqlite"), busy_timeout_secs: 5.0 },
        )).unwrap());
        storage.open(&locus_kit::schema::schema()).unwrap();
        if let Some(version) = stamp {
            EstateFormatStore::new(Arc::clone(&storage)).stamp(version, 0).unwrap();
        }
        if older_layout {
            let db = rusqlite::Connection::open(&path).unwrap();
            assert_eq!(db.execute(
                "DELETE FROM _storagekit_migrations WHERE kit_id = ?1", ["persistence-kit-layout"],
            ).unwrap(), 1);
        }
        let bytes = || {
            let journal = match std::fs::read(&wal) {
                Ok(bytes) => Some(bytes),
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
                Err(error) => panic!("read WAL for {name}: {error}"),
            };
            (std::fs::read(&path).unwrap(), journal)
        };
        let before = bytes();
        let result = admit_migration_chain(storage.as_ref(), false);
        match refusal {
            Some(expected) => assert_eq!(result.unwrap_err().to_string(), expected, "{name}"),
            None => assert_eq!(result, Ok(StampAdmission::Current), "{name}"),
        }
        assert_eq!(bytes(), before, "{name}");
    }
}

#[cfg(feature = "migration-v1-0-to-v1-1")]
#[test]
fn admit_migration_chain_refuses_without_writing() {
    let future = EstateFormatVersion { major: 9, minor: 0 };
    let below = EstateFormatVersion { major: 0, minor: 9 };
    for (name, stamp, expected) in [
        ("future", future, MigrationChainError::UnsupportedFuture {
            found: future, current: EstateFormatVersion::CURRENT,
        }),
        ("below floor", below, MigrationChainError::BelowCompiledFloor {
            found: below, floor: EstateFormatVersion { major: 1, minor: 0 },
        }),
    ] {
        let dir = ScratchDir::new("admit-over-storage");
        let path = dir.join("estate.sqlite");
        let wal = dir.join("estate.sqlite-wal");
        let config = || EstateConfiguration::new(
            uuid::Uuid::new_v4(),
            BackendConfiguration::Sqlite {
                path: path.to_string_lossy().into_owned(),
                busy_timeout_secs: 5.0,
            },
        );
        let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config()).unwrap());
        storage.open(&EstateFormatStore::schema_declaration()).unwrap();
        EstateFormatStore::new(Arc::clone(&storage)).stamp(stamp, 1_790_500_000_000).unwrap();

        let read_wal = || match std::fs::read(&wal) {
            Ok(bytes) => Some(bytes),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => None,
            Err(error) => panic!("read WAL for {name}: {error}"),
        };
        let before = (std::fs::read(&path).unwrap(), read_wal());
        let token = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
        let result = upgrade_storage(&storage, Some(&token));
        assert!(matches!(result, Err(actual) if actual == expected), "{name}");
        assert_eq!((std::fs::read(&path).unwrap(), read_wal()), before, "{name}");
    }
}
