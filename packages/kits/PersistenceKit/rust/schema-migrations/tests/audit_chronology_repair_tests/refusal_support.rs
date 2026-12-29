use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, repair_audit_chronology, SchemaMigrationError};
use persistence_kit::StorageError;
use rusqlite::types::Value;
use uuid::Uuid;
use crate::historical_fixtures;

use super::estate_support::historical_estate;
use super::observer_support::Observer;
use super::probe_support::{index_entries, literal_entries, stored, stored_in};
use super::row_support::{at, insert_with_packed, packed};
use super::support::{INDEXES, REPAIR_NOW_MS, TempDb, copy_historical_fixture, raw, storage_at};

pub(super) fn refused_packed_estate(path: &str, hlcs: &[Value]) -> (Uuid, Vec<Uuid>) {
    let conn = copy_historical_fixture(path, "SENTINEL_RUST");
    let sentinel = historical_fixtures::event_id(historical_fixtures::variant_number("SENTINEL_RUST"), 1);
    let refused = hlcs.iter().map(|hlc| insert_with_packed(&conn, hlc.clone())).collect();
    (sentinel, refused)
}

pub(super) fn assert_non_integer_packed_refused(tag: &str, hlc: Value, quoted: &str) {
    let db = TempDb::new(tag);
    let (sentinel, refused) = refused_packed_estate(&db.0, std::slice::from_ref(&hlc));
    let storage = storage_at(&db.0);
    let observer = Observer::open(&db.0);
    let (data, schema) = (observer.data_version(), observer.schema_version());
    let changes = storage.repair_connection_total_changes();
    let err = repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect_err("a non-INTEGER packed hlc is refused");
    assert!(matches!(&err, SchemaMigrationError::Storage(StorageError::CorruptStoredValue { table, column, stored_text })
        if table == "_storagekit_audit" && column == "hlc" && stored_text == quoted),
        "exact refusal for {quoted}: {err:?}");
    assert_eq!(storage.repair_connection_total_changes(), changes, "the repair connection changes no row");

    let conn = raw(&db.0);
    assert_eq!(
        stored_in(&conn, "_storagekit_audit", refused[0]),
        (hlc, Some(5), Some(1), Some(1)),
        "the refused row is unchanged"
    );
    assert_eq!(
        stored_in(&conn, "_storagekit_audit", sentinel),
        (Value::Integer(packed(at(1_000_000_000, 0, 1))), Some(0), Some(0), Some(0)),
        "the eligible row is not written"
    );
    for (index, _) in INDEXES {
        assert_eq!(literal_entries(&conn, index), 1, "{index} keeps its stale entry: no DDL ran");
    }
    assert_eq!(observer.audit_rows(), 2, "no row is added or removed");
    assert_eq!((observer.data_version(), observer.schema_version()), (data, schema), "no commit");
}

pub(super) fn assert_abort_trigger_backend_error_and_rollback(tag: &str, message: &str) {
    let db = TempDb::new(tag);
    let seeded = historical_estate(&db.0);
    let conn = raw(&db.0);
    conn.execute_batch(&format!(
        r#"CREATE TRIGGER "pk_chrono_forced_abort" BEFORE UPDATE ON "_storagekit_audit"
           BEGIN SELECT RAISE(ABORT, '{message}'); END"#,
    ))
    .expect("install the abort trigger");
    let rows_before: Vec<_> = seeded.iter().map(|s| stored(&conn, s.event)).collect();
    let indexes_before: Vec<_> = INDEXES.iter().map(|(index, _)| index_entries(&conn, index)).collect();
    drop(conn);

    let storage = storage_at(&db.0);
    let observer = Observer::open(&db.0);
    let versions_before = (observer.data_version(), observer.schema_version());
    let err = repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect_err("the forced abort must fail the repair");
    assert!(matches!(&err, SchemaMigrationError::Storage(StorageError::BackendError { underlying }) if underlying == message),
        "abort trigger must propagate BackendError with unchanged message {message:?}; got {err:?}");

    let conn = raw(&db.0);
    for ((index, _), entries) in INDEXES.iter().zip(indexes_before) {
        assert_eq!(index_entries(&conn, index), entries, "{index} entries roll back exactly");
        assert_eq!(literal_entries(&conn, index), 3, "{index} keeps its stale entries after the rollback");
    }
    for (s, before) in seeded.iter().zip(rows_before) {
        assert_eq!(stored(&conn, s.event), before, "every packed hlc and split tuple rolls back");
    }
    assert_eq!(observer.audit_rows(), seeded.len() as i64, "no row is added or removed");
    assert_eq!((observer.data_version(), observer.schema_version()), versions_before, "no repair commit");
}
