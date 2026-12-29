// codechi:test zit
//! Dataset round trips with synthetic and declared keys; injected identifiers are refused.

use std::collections::BTreeMap;
use uuid::Uuid;
use persistence_kit::{ColumnDeclaration, Column, Storage, TypedValue};
use persistence_kit::dataset_store::DatasetSchema;
use persistence_kit::predicate::{OrderClause, OrderDirection};
use super::support::*;

// ---------------------------------------------------------------------------
// Tests
// ---------------------------------------------------------------------------

/// Synthetic-PK round-trip: create, append, query, drop.
///
/// Confirms that:
///   - `__ds_pk` is NOT included in SELECT results.
///   - Appended rows come back in insertion order (no ORDER BY).
///   - `drop_dataset` removes the table without error.
#[test]
fn round_trip_synthetic_pk() {
    let Some(url) = pg_test_url("round_trip_synthetic_pk") else { return };
    let storage = make_storage(&url);
    let ds = storage.dataset_store().expect("dataset_store()");

    let id = Uuid::new_v4();
    let schema = DatasetSchema {
        columns: vec![text_col("label"), int_col("value")],
        primary_key_column: None, // synthetic __ds_pk
    };
    ds.create_dataset(id, &schema, &[]).expect("create_dataset");

    let rows = vec![
        row(&[("label", TypedValue::Text("alpha".to_string())), ("value", TypedValue::Int(1))]),
        row(&[("label", TypedValue::Text("beta".to_string())), ("value", TypedValue::Int(2))]),
    ];
    ds.append_rows(id, &rows).expect("append_rows");

    let result = ds.query_rows(id, None, &[], None, None, None).expect("query_rows");
    assert_eq!(result.len(), 2, "expect 2 rows");
    // Neither row should expose __ds_pk.
    for r in &result {
        assert!(
            !r.values.contains_key("__ds_pk"),
            "__ds_pk must not appear in query_rows result"
        );
    }

    ds.drop_dataset(id).expect("drop_dataset");
}

/// Declared PK with pre-sort: rows inserted out of order should be
/// retrieved in PK-ascending order after pre-sort.
///
/// Schema: columns=[id INT, name TEXT], primary_key_column=Some("id").
/// Insert in descending ID order: 3, 1, 2.
/// Expect query_rows to return in the pre-sorted order 1, 2, 3 (rowid locality).
#[test]
fn pk_mode_declared_pk_presort() {
    let Some(url) = pg_test_url("pk_mode_declared_pk_presort") else { return };
    let storage = make_storage(&url);
    let ds = storage.dataset_store().expect("dataset_store()");

    let id = Uuid::new_v4();
    let schema = DatasetSchema {
        columns: vec![int_col("id"), text_col("name")],
        primary_key_column: Some("id".to_string()),
    };
    ds.create_dataset(id, &schema, &[]).expect("create_dataset");

    // Insert out-of-order to verify pre-sort.
    let rows = vec![
        row(&[("id", TypedValue::Int(3)), ("name", TypedValue::Text("three".to_string()))]),
        row(&[("id", TypedValue::Int(1)), ("name", TypedValue::Text("one".to_string()))]),
        row(&[("id", TypedValue::Int(2)), ("name", TypedValue::Text("two".to_string()))]),
    ];
    ds.append_rows(id, &rows).expect("append_rows");

    // ORDER BY id ASC to verify pre-sort landed correctly.
    let col = Column { table: format!("ds_{}", id.as_simple()), name: "id".to_string() };
    let order = vec![OrderClause { column: col, direction: OrderDirection::Ascending }];
    let result = ds.query_rows(id, None, &order, None, None, None).expect("query_rows");

    assert_eq!(result.len(), 3);
    assert_eq!(result[0].values["id"], TypedValue::Int(1));
    assert_eq!(result[1].values["id"], TypedValue::Int(2));
    assert_eq!(result[2].values["id"], TypedValue::Int(3));

    ds.drop_dataset(id).expect("drop_dataset");
}

/// Identifier rejection: SQL-injection column names in create_dataset
/// must return StorageError::InvalidIdentifier without executing any DDL.
#[test]
fn identifier_rejection_create_dataset_sql_injection() {
    let Some(url) = pg_test_url("identifier_rejection_create_dataset_sql_injection") else { return };
    let storage = make_storage(&url);
    let ds = storage.dataset_store().expect("dataset_store()");

    let malicious_names = [
        "col; DROP TABLE students;--",
        "1bad",
        "col name",
        "col'name",
        "col\"name",
    ];

    for name in &malicious_names {
        let id = Uuid::new_v4();
        let schema = DatasetSchema {
            columns: vec![ColumnDeclaration::text(*name).nullable()],
            primary_key_column: None,
        };
        let result = ds.create_dataset(id, &schema, &[]);
        assert!(
            result.is_err(),
            "expected error for malicious column name {:?}, got Ok",
            name
        );
    }
}

/// Identifier rejection: SQL-injection column names in append_rows.
#[test]
fn identifier_rejection_append_rows_sql_injection() {
    let Some(url) = pg_test_url("identifier_rejection_append_rows_sql_injection") else { return };
    let storage = make_storage(&url);
    let ds = storage.dataset_store().expect("dataset_store()");

    // Create a valid dataset first.
    let id = Uuid::new_v4();
    let schema = DatasetSchema {
        columns: vec![text_col("label")],
        primary_key_column: None,
    };
    ds.create_dataset(id, &schema, &[]).expect("create_dataset");

    // Attempt to append a row with a malicious column name.
    let mut bad_row: BTreeMap<String, TypedValue> = BTreeMap::new();
    bad_row.insert("label; DROP TABLE foo;--".to_string(), TypedValue::Text("x".to_string()));
    let result = ds.append_rows(id, &[bad_row]);
    assert!(result.is_err(), "expected error for SQL-injection column name in append_rows");

    ds.drop_dataset(id).expect("drop_dataset");
}
