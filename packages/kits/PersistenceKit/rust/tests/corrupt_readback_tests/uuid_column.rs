// codechi:test zit
//! A corrupt UUID column reads back as `CorruptStoredValue`; a valid one still round-trips.

use crate::common;
use persistence_kit::{Storage, StorageError, StoragePredicate, TypedValue};
use common::ScratchDir;
use std::collections::BTreeMap;
use uuid::Uuid;

use super::support::{make_sqlite, raw_exec, uuid_schema};

// ─────────────────────────────────────────────────────────────────────
// UUID corruption
// ─────────────────────────────────────────────────────────────────────

#[test]
fn corrupt_uuid_column_returns_corrupt_stored_value() {
    let scratch = ScratchDir::new("corrupt_uuid");
    let path = scratch.file("estate.sqlite");

    let row_id = Uuid::new_v4();
    let ref_id = Uuid::new_v4();

    // Write a valid row.
    {
        let storage = make_sqlite(&path);
        storage.open(&uuid_schema("uuid-corrupt-test")).expect("open schema");
        let rs = Storage::row_store(&storage);
        let mut values = BTreeMap::new();
        values.insert("row_id".to_string(), TypedValue::Uuid(row_id));
        values.insert("ref_id".to_string(), TypedValue::Uuid(ref_id));
        values.insert("label".to_string(), TypedValue::Text("valid".to_string()));
        rs.insert("items", values).expect("insert");
    } // storage drops and connection closes

    // Verify clean round-trip before corruption.
    {
        let storage = make_sqlite(&path);
        storage.open(&uuid_schema("uuid-corrupt-test")).expect("open schema");
        let rs = Storage::row_store(&storage);
        let pred = StoragePredicate::Eq(
            persistence_kit::Column::new("items", "row_id"),
            TypedValue::Uuid(row_id),
        );
        let rows = rs.query("items", Some(&pred), &[], None, None).expect("query");
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].get("ref_id"), Some(&TypedValue::Uuid(ref_id)));
    }

    // Corrupt the ref_id column.
    raw_exec(
        &path,
        &format!(
            "UPDATE \"items\" SET \"ref_id\" = 'NOT-A-UUID' WHERE \"row_id\" = '{}'",
            row_id.to_string().to_uppercase()
        ),
    );

    // Read-back must fail with CorruptStoredValue, not return TypedValue::Uuid(Uuid::nil()).
    let storage = make_sqlite(&path);
    storage.open(&uuid_schema("uuid-corrupt-test")).expect("open schema");
    let rs = Storage::row_store(&storage);
    let pred = StoragePredicate::Eq(
        persistence_kit::Column::new("items", "row_id"),
        TypedValue::Uuid(row_id),
    );
    let result = rs.query("items", Some(&pred), &[], None, None);
    match result {
        Err(StorageError::CorruptStoredValue { table, column, stored_text }) => {
            assert_eq!(table, "items");
            assert_eq!(column, "ref_id");
            assert_eq!(stored_text, "NOT-A-UUID");
        }
        Err(other) => panic!("expected CorruptStoredValue, got: {:?}", other),
        Ok(rows) => panic!(
            "expected Err(CorruptStoredValue) but got Ok with {} rows: {:?}",
            rows.len(),
            rows.first().and_then(|r| r.get("ref_id"))
        ),
    }
}

#[test]
fn valid_uuid_still_round_trips_correctly() {
    let scratch = ScratchDir::new("valid_uuid");
    let path = scratch.file("estate.sqlite");

    let row_id = Uuid::new_v4();
    let ref_id = Uuid::new_v4();

    let storage = make_sqlite(&path);
    storage.open(&uuid_schema("uuid-valid-test")).expect("open schema");
    let rs = Storage::row_store(&storage);
    let mut values = BTreeMap::new();
    values.insert("row_id".to_string(), TypedValue::Uuid(row_id));
    values.insert("ref_id".to_string(), TypedValue::Uuid(ref_id));
    values.insert("label".to_string(), TypedValue::Text("ok".to_string()));
    rs.insert("items", values).expect("insert");

    let pred = StoragePredicate::Eq(
        persistence_kit::Column::new("items", "row_id"),
        TypedValue::Uuid(row_id),
    );
    let rows = rs
        .query("items", Some(&pred), &[], None, None)
        .expect("query");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("ref_id"), Some(&TypedValue::Uuid(ref_id)));
}
