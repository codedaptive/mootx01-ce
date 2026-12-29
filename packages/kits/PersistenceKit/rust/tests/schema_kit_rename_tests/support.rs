//! Shared storages for the rename tests: SQLite, uncached PostgreSQL, the replay-probe ladder.

use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, EstateCacheConfig, EstateConfiguration, Migration,
    PostgresStorage, SchemaDeclaration, SchemaOperation, SqliteStorage, Storage, TableDeclaration,
};
use uuid::Uuid;
use crate::common;
use common::{ScratchDir, Scratched};

pub(super) fn sqlite_storage() -> Scratched<SqliteStorage> {
    let scratch = ScratchDir::new("pk_rename");
    let path = scratch.path().join("estate.sqlite");
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: path.to_string_lossy().into_owned(),
            busy_timeout_secs: 5.0,
        },
    ))
    .expect("sqlite storage");
    Scratched::new(storage, scratch)
}

/// A three-version ladder under `kit_id`. The 2 → 3 step inserts one probe
/// row, so the probe table's row count is the number of times the ladder
/// has run on this file.
pub(super) fn ladder(kit_id: &str) -> SchemaDeclaration {
    SchemaDeclaration::new(
        kit_id,
        3,
        vec![TableDeclaration::new(
            "rename_probe",
            vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("note")],
            vec!["id".to_string()],
        )],
    )
    .with_migrations(vec![
        Migration { from_version: 0, to_version: 1, operations: vec![] },
        Migration { from_version: 1, to_version: 2, operations: vec![] },
        Migration {
            from_version: 2,
            to_version: 3,
            operations: vec![SchemaOperation::Custom {
                sqlite: Some(format!(
                    "INSERT INTO \"rename_probe\" (\"id\", \"note\") VALUES ('{}', 'ladder ran')",
                    Uuid::new_v4()
                )),
                postgresql: None,
            }],
        },
    ])
}

pub(super) fn probe_rows(storage: &dyn Storage) -> usize {
    storage
        .row_store()
        .query("rename_probe", None, &[], None, None)
        .expect("query probe")
        .len()
}

/// An uncached PostgreSQL store, as the SQLite twins are, so that reads decode
/// against the registered declaration rather than a cached copy.
pub(super) fn pg_uncached_storage(url: &str) -> PostgresStorage {
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size: 1,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    );
    config.cache_config = EstateCacheConfig::disabled();
    PostgresStorage::new(config).expect("connect postgres")
}

/// As `pg_uncached_storage`, with `pool_size` connections. A caught-then-committed
/// migrate needs two: the owner's transaction holds one, and the PostgreSQL
/// migrate runs on another, since it never joins the owner's transaction.
pub(super) fn pg_uncached_storage_with_pool(url: &str, pool_size: usize) -> PostgresStorage {
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Postgresql {
            connection_string: url.to_string(),
            pool_size,
            connection_timeout_secs: 5.0,
            idle_timeout_secs: 30.0,
        },
    );
    config.cache_config = EstateCacheConfig::disabled();
    PostgresStorage::new(config).expect("connect postgres")
}

/// Close on both success and unwinding, just as Swift's withStorage closes on
/// both the returning and throwing paths. Each call creates a fresh registry.
pub(super) fn with_reopened_pg_storage(url: &str, body: impl FnOnce(&PostgresStorage)) {
    struct CloseOnDrop(PostgresStorage);
    impl Drop for CloseOnDrop {
        fn drop(&mut self) {
            let _ = self.0.close();
        }
    }
    let storage = CloseOnDrop(pg_uncached_storage_with_pool(url, 2));
    body(&storage.0);
}
