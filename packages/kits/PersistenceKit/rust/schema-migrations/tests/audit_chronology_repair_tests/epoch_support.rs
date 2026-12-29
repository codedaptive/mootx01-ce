use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, repair_audit_chronology, SchemaMigrationError};
use persistence_kit::StorageError;
use rusqlite::types::Value;
use rusqlite::Connection;

use super::legacy_support::{EPOCH_NOW_REASON, applied_at, file_bytes, table_exists};
use super::observer_support::Observer;
use super::support::{raw, storage_at};

fn schema_objects(conn: &Connection) -> Vec<(String, String)> {
    let mut stmt = conn
        .prepare(r#"SELECT "name", COALESCE("sql", '') FROM sqlite_master ORDER BY "name""#)
        .expect("prepare the schema read");
    stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .expect("query the schema")
        .map(|row| row.expect("schema row"))
        .collect()
}

fn estate_state(path: &str, observer: &Observer) -> (Vec<(String, String)>, Vec<(String, Value)>, i64) {
    let conn = raw(path);
    let ledger = if table_exists(&conn, "_storagekit_migrations") { applied_at(&conn) } else { Vec::new() };
    (schema_objects(&conn), ledger, observer.audit_rows())
}

pub(super) fn assert_epoch_now_refused(path: &str, tag: &str) {
    let storage = storage_at(path);
    let observer = Observer::open(path);
    let before = estate_state(path, &observer);
    let versions = (observer.data_version(), observer.schema_version());
    let changes = storage.repair_connection_total_changes();
    let files = file_bytes(path);
    let err = repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), 0).expect_err("the epoch now is refused");
    assert!(
        matches!(&err, SchemaMigrationError::Storage(StorageError::InvalidConfiguration { reason }) if reason == EPOCH_NOW_REASON),
        "the epoch now is refused with the fixed reason ({tag}): {err:?}"
    );
    assert_eq!(storage.repair_connection_total_changes(), changes, "the refusal changes no row ({tag})");
    assert_eq!((observer.data_version(), observer.schema_version()), versions, "the refusal commits nothing ({tag})");
    assert_eq!(file_bytes(path), files, "the refusal writes no file byte ({tag})");
    assert_eq!(
        estate_state(path, &observer),
        before,
        "the refusal leaves the schema, ledger and rows as they were ({tag})"
    );
}
