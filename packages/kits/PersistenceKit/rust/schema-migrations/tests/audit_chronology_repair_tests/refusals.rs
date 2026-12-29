// codechi:test zit
use persistence_kit_schema_migrations::{mint_schema_upgrade_admission, repair_audit_chronology, SchemaMigrationError};
use persistence_kit::StorageError;
use rusqlite::types::Value;
use rusqlite::params;
use crate::historical_fixtures;
use super::observer_support::Observer;
use super::probe_support::{literal_entries, stored, stored_in};
use super::refusal_support::{assert_non_integer_packed_refused, refused_packed_estate};
use super::row_support::{Stored, at, insert_stored, packed};
use super::support::{INDEXES, REPAIR_NOW_MS, TempDb, copy_historical_fixture, raw, storage_at};

#[test]
fn null_packed_source_refused_before_any_write() {
    let db = TempDb::new("null_hlc");
    let conn = copy_historical_fixture(&db.0, "SENTINEL_RUST");
    let sentinel_event = historical_fixtures::event_id(historical_fixtures::variant_number("SENTINEL_RUST"), 1);
    insert_stored(&conn, Stored { hlc: None, physical: Some(5), logical: Some(1), node: Some(1) });
    drop(conn);

    let storage = storage_at(&db.0);
    let observer = Observer::open(&db.0);
    let (data, schema) = (observer.data_version(), observer.schema_version());
    let changes = storage.repair_connection_total_changes();
    let err = repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect_err("a NULL packed hlc is refused");
    assert!(matches!(&err, SchemaMigrationError::Storage(StorageError::CorruptStoredValue { table, column, stored_text })
        if table == "_storagekit_audit" && column == "hlc" && stored_text == "NULL"),
        "exact NULL-packed refusal: {err:?}");
    assert_eq!(storage.repair_connection_total_changes(), changes, "the repair connection changes no row");

    let conn = raw(&db.0);
    assert_eq!(
        stored(&conn, sentinel_event),
        (Some(packed(at(1_000_000_000, 0, 1))), Some(0), Some(0), Some(0)),
        "the eligible row is not written"
    );
    for (index, _) in INDEXES {
        assert_eq!(literal_entries(&conn, index), 1, "{index} keeps its stale entry: no DDL ran");
    }
    assert_eq!(observer.audit_rows(), 2, "no row is added or removed");
    assert_eq!((observer.data_version(), observer.schema_version()), (data, schema), "no commit");
}

#[test]
fn text_packed_hlc_refused_before_any_write() {
    assert_non_integer_packed_refused("text_hlc", Value::Text("abc".into()), "'abc'");
}

#[test]
fn invalid_utf8_text_packed_hlc_refused_before_any_write() {
    let db = TempDb::new("invalid_utf8_text_hlc");
    let (sentinel, refused) = refused_packed_estate(&db.0, &[Value::Blob(vec![0xFF])]);
    {
        let conn = raw(&db.0);
        conn.execute(
            r#"UPDATE "_storagekit_audit" SET "hlc" = CAST(X'FF' AS TEXT) WHERE "event_id" = ?1"#,
            params![refused[0].to_string()],
        ).expect("store malformed UTF-8 as TEXT");
    }
    let storage = storage_at(&db.0);
    let observer = Observer::open(&db.0);
    let (data, schema) = (observer.data_version(), observer.schema_version());
    let changes = storage.repair_connection_total_changes();
    let err = repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect_err("a non-INTEGER packed hlc is refused");
    assert!(matches!(&err, SchemaMigrationError::Storage(StorageError::CorruptStoredValue { table, column, stored_text })
        if table == "_storagekit_audit" && column == "hlc" && stored_text == "'\u{FFFD}'"),
        "the quoted diagnostic uses lossy UTF-8 decoding: {err:?}");
    assert_eq!(storage.repair_connection_total_changes(), changes, "the repair connection changes no row");

    let conn = raw(&db.0);
    let damaged: (Vec<u8>, String, i64, i64, i64) = conn.query_row(
        r#"SELECT CAST("hlc" AS BLOB), typeof("hlc"), "physical_time", "logical_count", "node_id"
           FROM "_storagekit_audit" NOT INDEXED WHERE "event_id" = ?1"#,
        params![refused[0].to_string()],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?)),
    ).expect("read the malformed TEXT without decoding it");
    assert_eq!(damaged, (vec![0xFF], "text".into(), 5, 1, 1), "the refused row is unchanged");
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

#[test]
fn real_packed_hlc_refused_before_any_write() {
    assert_non_integer_packed_refused("real_hlc", Value::Real(0.5), "0.5");
}

#[test]
fn blob_packed_hlc_refused_before_any_write() {
    assert_non_integer_packed_refused("blob_hlc", Value::Blob(vec![0x01]), "X'01'");
}

#[test]
fn first_non_integer_packed_row_in_rowid_order_is_reported() {
    let db = TempDb::new("rowid_order");
    refused_packed_estate(&db.0, &[Value::Real(0.5), Value::Text("abc".into())]);
    let storage = storage_at(&db.0);
    let changes = storage.repair_connection_total_changes();
    let err = repair_audit_chronology(&storage, Some(&mint_schema_upgrade_admission()), REPAIR_NOW_MS).expect_err("a non-INTEGER packed hlc is refused");
    assert!(matches!(&err, SchemaMigrationError::Storage(StorageError::CorruptStoredValue { table, column, stored_text })
        if table == "_storagekit_audit" && column == "hlc" && stored_text == "0.5"),
        "the first offending row in rowid order is named: {err:?}");
    assert_eq!(storage.repair_connection_total_changes(), changes, "the repair connection changes no row");
}
