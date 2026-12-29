// codechi:test zit

use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{
    BackendConfiguration, EstateCacheConfig, EstateConfiguration, IsolationLevel, SqliteStorage,
    Storage, StorageError,
};
use uuid::Uuid;
use crate::common;
use common::{uncached_sqlite_storage, ScratchDir, TestDatabase};

use super::support::*;
use super::support_records::*;
use super::support_hop_targets::*;
use super::support_hop_asserts::*;

#[test]
fn sqlite_later_hop_failure_outside_transaction_keeps_committed_layout() {
    let storage = uncached_sqlite_storage!();
    storage.open(&records_v1()).expect("open records v1");
    seed_one_record(&*storage);
    let failed = crate::admitted::sqlite(&storage, &later_hop_target());
    assert!(
        matches!(failed, Err(StorageError::MigrationFailed { version: 3, .. })),
        "the 2 -> 3 hop fails at version 3: {failed:?}"
    );
    assert_later_hop_kept_committed_layout(&*storage);
}

#[test]
fn sqlite_later_hop_failure_caught_then_committed_keeps_committed_layout() {
    let storage = uncached_sqlite_storage!();
    storage.open(&records_v1()).expect("open records v1");
    seed_one_record(&*storage);
    storage
        .transaction(IsolationLevel::Serializable, &mut |_| {
            let failed = crate::admitted::sqlite(&storage, &later_hop_target());
            assert!(
                matches!(failed, Err(StorageError::MigrationFailed { version: 3, .. })),
                "the 2 -> 3 hop fails at version 3: {failed:?}"
            );
            Ok(())
        })
        .expect("the owner commits after catching the later-hop failure");
    assert_later_hop_kept_committed_layout(&*storage);
}

#[test]
fn postgres_later_hop_failure_outside_transaction_keeps_committed_layout() {
    let Some(db) = TestDatabase::from_env("postgres_later_hop_failure_outside_transaction_keeps_committed_layout")
    else {
        return;
    };
    let storage = pg_uncached_storage(db.url());
    storage.open(&records_v1()).expect("open records v1");
    seed_one_record(&storage);
    let failed = crate::admitted::pg(&storage, &later_hop_target());
    assert!(
        matches!(failed, Err(StorageError::MigrationFailed { version: 3, .. })),
        "the 2 -> 3 hop fails at version 3: {failed:?}"
    );
    assert_later_hop_kept_committed_layout(&storage);
}

#[test]
fn sqlite_later_hop_failure_on_reopened_estate_keeps_committed_layout() {
    let scratch = ScratchDir::new("pk_reopened_hop");
    let mut config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: scratch.file("estate.sqlite"),
            busy_timeout_secs: 5.0,
        },
    );
    config.cache_config = EstateCacheConfig::disabled();
    {
        let first = SqliteStorage::new(config.clone()).expect("first SQLite instance");
        first.open(&records_v1()).expect("open records v1");
        seed_one_record(&first);
        first.close().expect("close first SQLite instance");
    }
    let reopened = SqliteStorage::new(config).expect("reopened SQLite instance");
    let failed = crate::admitted::sqlite(&reopened, &later_hop_target());
    assert!(matches!(failed, Err(StorageError::MigrationFailed { version: 3, .. })),
        "the reopened 2 -> 3 hop must fail at version 3: {failed:?}");
    assert_records_lack(&reopened, &["score", "tag"], 1);
    assert_later_hop_kept_committed_layout(&reopened);

    let raw = persistence_kit::sqlite_open_v2(
        scratch.file("estate.sqlite"),
        rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY,
    )
    .expect("SQLite initialization must succeed")
    .expect("open read-only probe connection");
    let mut probe = raw.prepare("PRAGMA table_xinfo(\"records\")").expect("records columns");
    let physical_columns = probe.query_map([], |row| row.get::<_, String>(1))
        .expect("column names").collect::<rusqlite::Result<Vec<_>>>().expect("physical columns");
    assert_eq!(physical_columns, ["id", "name", "ref_id"]);

    reopened.close().expect("close reopened SQLite instance");
}

#[test]
fn postgres_later_hop_failure_on_reopened_estate_keeps_committed_layout() {
    let Some(db) = TestDatabase::from_env("postgres_later_hop_failure_on_reopened_estate_keeps_committed_layout")
    else { return; };
    with_reopened_pg_storage(db.url(), |first| {
        first.open(&records_v1()).expect("open records v1");
        seed_one_record(first);
    });
    with_reopened_pg_storage(db.url(), |reopened| {
        let failed = crate::admitted::pg(&reopened, &later_hop_target());
        assert!(matches!(failed, Err(StorageError::MigrationFailed { version: 3, .. })),
            "the reopened 2 -> 3 hop must fail at version 3: {failed:?}");
        assert_eq!(reopened.current_schema_version_for(OWNER_KIT).unwrap(), 2);
        let rows = reopened.row_store().query("records", None, &[], None, None)
            .expect("reopened records query must succeed with only committed columns");
        assert_eq!(rows.len(), 1, "the seeded row survives reopening");
        assert_eq!(rows[0].values.keys().map(String::as_str).collect::<Vec<_>>(),
            vec!["id", "name", "ref_id"], "the explicit SELECT list is the committed registry layout");
        assert_later_hop_kept_committed_layout(reopened);
        let mut raw = postgres::Client::connect(db.url(), postgres::NoTls).expect("raw PostgreSQL connection");
        let physical_columns: Vec<String> = raw.query(
            "SELECT column_name::text FROM information_schema.columns WHERE table_schema = $1 AND table_name = 'records' ORDER BY ordinal_position",
            &[&persistence_kit::postgres::ESTATE_SCHEMA_NAME],
        ).expect("records columns").iter().map(|row| row.get(0)).collect();
        assert_eq!(physical_columns, ["id", "name", "ref_id"]);
    });
}
