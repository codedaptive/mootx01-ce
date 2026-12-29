use locus_kit::schema;
use persistence_kit::pg_test_support::TestDatabase;
use persistence_kit::Storage;
use crate::scratch::ScratchDir;
use crate::v25_snapshot_hlc_fixture::*;
use crate::live_storage_fixture::pg_strings;

#[test]
fn sqlite_24_reopens_25_adding_snapshot_hlc_columns_without_backfill() {
    let scratch = ScratchDir::new("v25-snapshot-hlc");
    let path = scratch.file("estate.sqlite");
    let storage = sqlite(&path);
    storage.open(&declaration(24, false)).unwrap();
    assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 24);
    storage.close().unwrap();
    for sql in INSERTS { sqlite_sql(&path, sql, false); }
    let before = sqlite_sql(&path, ROWS, true);
    assert_eq!(before.len(), 3);
    assert_eq!(sqlite_sql(&path, EXPECTED_ROWS, true), IDS);
    incomplete(&sqlite(&path));
    let storage = sqlite(&path);
    crate::support::upgrade(&storage);
    assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 25);
    assert_eq!(sqlite_sql(&path, ROWS, true), before);
    assert_eq!(sqlite_sql(&path, ZEROS, true), IDS);
    assert_eq!(sqlite_sql(&path, SQLITE_COLUMNS, true), SQLITE_FACTS);
    storage.close().unwrap();

    sqlite_sql(&path, "UPDATE snapshot_registry SET physical_time = 1700000000123, logical_count = 7, node_id = 42 WHERE snapshot_id = 'c'", false);
    sqlite_sql(&path, "UPDATE _storagekit_migrations SET version = 24 WHERE kit_id = 'LocusKit'", false);
    assert_eq!(sqlite_sql(&path, "SELECT CAST(version AS TEXT) FROM _storagekit_migrations WHERE kit_id = 'LocusKit'", true), ["24"]);
    let storage = sqlite(&path);
    crate::support::upgrade(&storage);
    assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 25);
    assert_eq!(sqlite_sql(&path, "SELECT CAST(physical_time AS TEXT) || '|' || CAST(logical_count AS TEXT) || '|' || CAST(node_id AS TEXT) FROM snapshot_registry WHERE snapshot_id = 'c'", true), ["1700000000123|7|42"]);
    assert_eq!(sqlite_sql(&path, ROWS, true), before);
    assert_eq!(sqlite_sql(&path, ZEROS, true), ["a", "b"]);
    assert_eq!(sqlite_sql(&path, SQLITE_COLUMNS, true), SQLITE_FACTS);
    storage.close().unwrap();
    for declaration in [schema::schema(), declaration(25, true)] {
        let storage = sqlite(&path);
        storage.open_existing(&declaration).unwrap();
        storage.close().unwrap();
    }
}

#[test]
fn sqlite_fresh_estate_has_snapshot_hlc_columns_at_25() {
    let scratch = ScratchDir::new("v25-snapshot-fresh");
    let path = scratch.file("estate.sqlite");
    let storage = sqlite(&path);
    schema::open_current(&storage, false).unwrap();
    assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 25);
    assert_eq!(sqlite_sql(&path, SQLITE_COLUMNS, true), SQLITE_FACTS);
    storage.close().unwrap();
    for declaration in [schema::schema(), declaration(25, true)] {
        let storage = sqlite(&path);
        storage.open_existing(&declaration).unwrap();
        storage.close().unwrap();
    }
}

#[test]
fn live_postgresql_24_reopens_25_adding_snapshot_hlc_columns_without_backfill() {
    let Some(database) = TestDatabase::from_env("live_postgresql_24_reopens_25_adding_snapshot_hlc_columns_without_backfill") else {
        eprintln!("SKIPPED live_postgresql_24_reopens_25_adding_snapshot_hlc_columns_without_backfill: no PostgreSQL URL");
        return;
    };
    let storage = postgres(&database);
    storage.open(&declaration(24, false)).unwrap();
    assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 24);
    storage.close().unwrap();
    for sql in INSERTS { pg_sql(&database, sql); }
    let before = pg_sql(&database, ROWS);
    assert_eq!(before.len(), 3);
    assert_eq!(pg_sql(&database, EXPECTED_ROWS), IDS);
    incomplete(&postgres(&database));
    let storage = postgres(&database);
    crate::support::upgrade(&storage);
    assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 25);
    assert_eq!(pg_sql(&database, ROWS), before);
    assert_eq!(pg_sql(&database, ZEROS), IDS);
    assert_eq!(pg_columns(&database), PG_FACTS);
    storage.close().unwrap();

    pg_sql(&database, "UPDATE snapshot_registry SET physical_time = 1700000000123, logical_count = 7, node_id = 42 WHERE snapshot_id = 'c'");
    pg_strings(&database, "UPDATE moot._storagekit_meta SET value = '24' WHERE key = 'schema_version:LocusKit'");
    assert_eq!(pg_strings(&database, "SELECT value FROM moot._storagekit_meta WHERE key = 'schema_version:LocusKit'"), ["24"]);
    let storage = postgres(&database);
    crate::support::upgrade(&storage);
    assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 25);
    assert_eq!(pg_sql(&database, "SELECT CAST(physical_time AS TEXT) || '|' || CAST(logical_count AS TEXT) || '|' || CAST(node_id AS TEXT) FROM snapshot_registry WHERE snapshot_id = 'c'"), ["1700000000123|7|42"]);
    assert_eq!(pg_sql(&database, ROWS), before);
    assert_eq!(pg_sql(&database, ZEROS), ["a", "b"]);
    assert_eq!(pg_columns(&database), PG_FACTS);
    storage.close().unwrap();
    for declaration in [schema::schema(), declaration(25, true)] {
        let storage = postgres(&database);
        storage.open_existing(&declaration).unwrap();
        storage.close().unwrap();
    }
}

#[test]
fn live_postgresql_fresh_estate_has_snapshot_hlc_columns_at_25() {
    let Some(database) = TestDatabase::from_env("live_postgresql_fresh_estate_has_snapshot_hlc_columns_at_25") else {
        eprintln!("SKIPPED live_postgresql_fresh_estate_has_snapshot_hlc_columns_at_25: no PostgreSQL URL");
        return;
    };
    let storage = postgres(&database);
    schema::open_current(&storage, false).unwrap();
    assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 25);
    assert_eq!(pg_columns(&database), PG_FACTS);
    storage.close().unwrap();
    for declaration in [schema::schema(), declaration(25, true)] {
        let storage = postgres(&database);
        storage.open_existing(&declaration).unwrap();
        storage.close().unwrap();
    }
}
