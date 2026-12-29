use locus_kit::schema;
use persistence_kit::pg_test_support::TestDatabase;
use persistence_kit::{sqlite_open_v2, Storage};
use rusqlite::OpenFlags;
use crate::live_storage_fixture::{pg_strings, postgres, sqlite};
use crate::scratch::ScratchDir;
use crate::v24_index_fixture::*;

#[test]
fn sqlite_23_reopens_25_dropping_only_legacy_indices_and_preserving_rows() {
    let scratch = ScratchDir::new("v24-index-drop");
    let path = scratch.file("estate.sqlite");
    let before_rows = {
        let storage = sqlite(&path);
        storage.open(&schema_23()).unwrap();
        seed(&storage);
        assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 23);
        let rows = snapshot(&storage);
        require_populated(&rows);
        storage.close().unwrap();
        rows
    };
    {
        let connection = sqlite_open_v2(&path, OpenFlags::SQLITE_OPEN_READ_WRITE).unwrap().unwrap();
        for sql in legacy_ddl("") { connection.execute_batch(&sql).unwrap(); }
    }
    let before_names = sqlite_catalog(&path);
    require_before(&before_names);
    let storage = sqlite(&path);
    crate::support::upgrade(&storage);
    assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 25);
    let after_rows = snapshot(&storage);
    require_populated(&after_rows);
    assert_eq!(after_rows, before_rows);
    require_after(&sqlite_catalog(&path), Some(&before_names));
    storage.close().unwrap();
}

#[test]
fn live_postgresql_23_drops_only_legacy_indices_and_preserves_rows() {
    let Some(database) = TestDatabase::from_env("live_postgresql_23_drops_only_legacy_indices_and_preserves_rows") else {
        eprintln!("SKIPPED live_postgresql_23_drops_only_legacy_indices_and_preserves_rows: no PostgreSQL URL");
        return;
    };
    let before_rows = {
        let storage = postgres(&database);
        storage.open(&schema_23()).unwrap();
        seed(&storage);
        assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 23);
        let rows = snapshot(&storage);
        require_populated(&rows);
        storage.close().unwrap();
        rows
    };
    for sql in legacy_ddl("moot.") { pg_strings(&database, &sql); }
    let before_names = pg_strings(&database, PG_CATALOG).into_iter().collect();
    require_before(&before_names);
    let storage = postgres(&database);
    crate::support::upgrade(&storage);
    assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 25);
    let after_rows = snapshot(&storage);
    require_populated(&after_rows);
    assert_eq!(after_rows, before_rows);
    let after_names = pg_strings(&database, PG_CATALOG).into_iter().collect();
    require_after(&after_names, Some(&before_names));
    storage.close().unwrap();
}

#[test]
fn live_postgresql_fresh_estate_opens_at_25_with_absent_legacy_indices() {
    let Some(database) = TestDatabase::from_env("live_postgresql_fresh_estate_opens_at_25_with_absent_legacy_indices") else {
        eprintln!("SKIPPED live_postgresql_fresh_estate_opens_at_25_with_absent_legacy_indices: no PostgreSQL URL");
        return;
    };
    assert!(pg_strings(&database, PG_CATALOG).is_empty());
    let storage = postgres(&database);
    schema::open_current(&storage, false).expect("fresh PostgreSQL estate");
    assert_eq!(storage.current_schema_version_for("LocusKit").unwrap(), 25);
    let names = pg_strings(&database, PG_CATALOG).into_iter().collect();
    require_after(&names, None);
    seed(&storage);
    require_populated(&snapshot(&storage));
    storage.close().unwrap();
}
