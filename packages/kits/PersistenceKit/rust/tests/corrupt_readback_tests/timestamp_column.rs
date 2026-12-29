// codechi:test zit
//! A corrupt timestamp column reads back as `CorruptStoredValue`; a valid one still round-trips.

use crate::common;
use persistence_kit::{Storage, StorageError, StoragePredicate, TypedValue};
use common::ScratchDir;
use std::collections::BTreeMap;
use uuid::Uuid;

use super::support::{make_sqlite, raw_exec, timestamp_schema};

// ─────────────────────────────────────────────────────────────────────
// Timestamp corruption
// ─────────────────────────────────────────────────────────────────────

#[test]
fn corrupt_timestamp_column_returns_corrupt_stored_value() {
    let scratch = ScratchDir::new("corrupt_ts");
    let path = scratch.file("estate.sqlite");

    let row_id = Uuid::new_v4();

    // Write a valid row with a real ISO-8601 timestamp.
    {
        let storage = make_sqlite(&path);
        storage.open(&timestamp_schema("ts-corrupt-test")).expect("open schema");
        let rs = Storage::row_store(&storage);
        let mut values = BTreeMap::new();
        values.insert("row_id".to_string(), TypedValue::Uuid(row_id));
        // 2023-11-14T22:13:20Z in Unix seconds
        values.insert("captured_at".to_string(), TypedValue::Timestamp(1_700_000_000));
        rs.insert("events", values).expect("insert");
    }

    // Corrupt the timestamp.
    raw_exec(
        &path,
        &format!(
            "UPDATE \"events\" SET \"captured_at\" = 'definitely-not-a-date' WHERE \"row_id\" = '{}'",
            row_id.to_string().to_uppercase()
        ),
    );

    // Read-back must fail with CorruptStoredValue, not return TypedValue::Timestamp(0).
    let storage = make_sqlite(&path);
    storage.open(&timestamp_schema("ts-corrupt-test")).expect("open schema");
    let rs = Storage::row_store(&storage);
    let pred = StoragePredicate::Eq(
        persistence_kit::Column::new("events", "row_id"),
        TypedValue::Uuid(row_id),
    );
    let result = rs.query("events", Some(&pred), &[], None, None);
    match result {
        Err(StorageError::CorruptStoredValue { table, column, stored_text }) => {
            assert_eq!(table, "events");
            assert_eq!(column, "captured_at");
            assert_eq!(stored_text, "definitely-not-a-date");
        }
        Err(other) => panic!("expected CorruptStoredValue, got: {:?}", other),
        Ok(rows) => panic!(
            "expected Err(CorruptStoredValue) but got Ok with {} rows: {:?}",
            rows.len(),
            rows.first().and_then(|r| r.get("captured_at"))
        ),
    }
}

#[test]
fn valid_timestamp_still_round_trips_correctly() {
    let scratch = ScratchDir::new("valid_ts");
    let path = scratch.file("estate.sqlite");

    let row_id = Uuid::new_v4();
    // 2023-11-14T22:13:20Z
    let original_secs: i64 = 1_700_000_000;

    let storage = make_sqlite(&path);
    storage.open(&timestamp_schema("ts-valid-test")).expect("open schema");
    let rs = Storage::row_store(&storage);
    let mut values = BTreeMap::new();
    values.insert("row_id".to_string(), TypedValue::Uuid(row_id));
    values.insert("captured_at".to_string(), TypedValue::Timestamp(original_secs));
    rs.insert("events", values).expect("insert");

    let pred = StoragePredicate::Eq(
        persistence_kit::Column::new("events", "row_id"),
        TypedValue::Uuid(row_id),
    );
    let rows = rs
        .query("events", Some(&pred), &[], None, None)
        .expect("query");
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].get("captured_at"),
        Some(&TypedValue::Timestamp(original_secs))
    );
}
