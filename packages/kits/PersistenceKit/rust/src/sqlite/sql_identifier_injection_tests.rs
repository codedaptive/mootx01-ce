// codechi:test zit
//! Unit tests: SQL-identifier injection is refused on every write path.

use super::*;
use crate::{
    BackendConfiguration, ColumnDeclaration, ColumnType, Column, EstateConfiguration,
    SchemaDeclaration, Storage, StoragePredicate, TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use uuid::Uuid;

/// Build a minimal in-memory SQLite estate with a single table `items`
/// (columns: `id` TEXT PK, `value` TEXT).
fn injection_test_storage() -> SqliteStorage {
    let schema = SchemaDeclaration::new(
        "injection_test",
        1,
        vec![TableDeclaration::new(
            "items",
            vec![
                ColumnDeclaration::new("id", ColumnType::Text),
                ColumnDeclaration::new("value", ColumnType::Text).nullable(),
            ],
            vec!["id".to_string()],
        )],
    );
    let config = EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite {
            path: ":memory:".into(),
            busy_timeout_secs: 5.0,
        },
    );
    let storage = SqliteStorage::new(config).expect("open in-memory sqlite");
    storage.open(&schema).expect("apply schema");
    storage
}

// ── Helpers: produce a values map with an injected column name ────────

fn inject_map(key: &str) -> BTreeMap<String, TypedValue> {
    let mut m = BTreeMap::new();
    m.insert(key.to_string(), TypedValue::Text("v".into()));
    m
}

// ── insert: injection attempts must be rejected ────────────────────────

/// A double-quote in a column name can escape the quoting delimiter and
/// alter the INSERT SQL. Must be rejected before the query is constructed.
#[test]
fn insert_rejects_column_name_with_double_quote() {
    let storage = injection_test_storage();
    let rs = Storage::row_store(&storage);
    let bad = inject_map("id\"; DROP TABLE items; --");
    let err = rs.insert("items", bad).unwrap_err();
    assert!(
        matches!(err, StorageError::InvalidIdentifier { .. }),
        "expected InvalidIdentifier, got: {err:?}"
    );
}

/// A semicolon in a column name allows statement stacking — classic
/// injection vector. Reject before the SQL string is built.
#[test]
fn insert_rejects_column_name_with_semicolon() {
    let storage = injection_test_storage();
    let rs = Storage::row_store(&storage);
    let bad = inject_map("id;DROP TABLE items");
    let err = rs.insert("items", bad).unwrap_err();
    assert!(matches!(err, StorageError::InvalidIdentifier { .. }));
}

/// A column name starting with a digit is not a valid SQL identifier and
/// is rejected regardless of other characters.
#[test]
fn insert_rejects_column_name_starting_with_digit() {
    let storage = injection_test_storage();
    let rs = Storage::row_store(&storage);
    let bad = inject_map("1evil");
    let err = rs.insert("items", bad).unwrap_err();
    assert!(matches!(err, StorageError::InvalidIdentifier { .. }));
}

/// A space in a column name breaks the token boundary in SQL and is rejected.
#[test]
fn insert_rejects_column_name_with_space() {
    let storage = injection_test_storage();
    let rs = Storage::row_store(&storage);
    let bad = inject_map("col name");
    let err = rs.insert("items", bad).unwrap_err();
    assert!(matches!(err, StorageError::InvalidIdentifier { .. }));
}

/// Valid identifiers must still work — the guard must not break normal writes.
#[test]
fn insert_accepts_valid_identifier() {
    let storage = injection_test_storage();
    let rs = Storage::row_store(&storage);
    let mut good = BTreeMap::new();
    good.insert("id".to_string(), TypedValue::Text("row1".into()));
    good.insert("value".to_string(), TypedValue::Text("hello".into()));
    rs.insert("items", good).expect("valid insert must succeed");
}

// ── upsert: value keys AND conflict columns must be validated ─────────

/// Injection attempt in the value-map key for an upsert.
#[test]
fn upsert_rejects_injected_value_column() {
    let storage = injection_test_storage();
    let rs = Storage::row_store(&storage);
    let bad = inject_map("id\"); DROP TABLE items; --");
    let err = rs.upsert("items", bad, &["id".to_string()]).unwrap_err();
    assert!(matches!(err, StorageError::InvalidIdentifier { .. }));
}

/// Injection attempt in the conflict-column list for an upsert.
#[test]
fn upsert_rejects_injected_conflict_column() {
    let storage = injection_test_storage();
    let rs = Storage::row_store(&storage);
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Text("row2".into()));
    values.insert("value".to_string(), TypedValue::Text("x".into()));
    // The conflict column name contains an injection payload.
    let bad_conflict = vec!["id\"); DROP TABLE items; --".to_string()];
    let err = rs.upsert("items", values, &bad_conflict).unwrap_err();
    assert!(matches!(err, StorageError::InvalidIdentifier { .. }));
}

/// Valid upsert must still succeed.
#[test]
fn upsert_accepts_valid_identifiers() {
    let storage = injection_test_storage();
    let rs = Storage::row_store(&storage);
    let mut values = BTreeMap::new();
    values.insert("id".to_string(), TypedValue::Text("row3".into()));
    values.insert("value".to_string(), TypedValue::Text("y".into()));
    rs.upsert("items", values, &["id".to_string()])
        .expect("valid upsert must succeed");
}

// ── update: SET column names must be validated ────────────────────────

/// Injection attempt in the column name for an update.
#[test]
fn update_rejects_injected_column() {
    let storage = injection_test_storage();
    let rs = Storage::row_store(&storage);
    let pred = StoragePredicate::Eq(
        Column::new("items", "id"),
        TypedValue::Text("row1".into()),
    );
    let bad = inject_map("value\"; DROP TABLE items; --");
    let err = rs.update("items", bad, &pred).unwrap_err();
    assert!(matches!(err, StorageError::InvalidIdentifier { .. }));
}

/// Valid update must still succeed.
#[test]
fn update_accepts_valid_identifier() {
    let storage = injection_test_storage();
    let rs = Storage::row_store(&storage);
    // Insert a row first.
    let mut v = BTreeMap::new();
    v.insert("id".to_string(), TypedValue::Text("upd1".into()));
    v.insert("value".to_string(), TypedValue::Text("before".into()));
    rs.insert("items", v).expect("insert for update test");
    // Update the `value` column by row id.
    let pred = StoragePredicate::Eq(
        Column::new("items", "id"),
        TypedValue::Text("upd1".into()),
    );
    let mut set = BTreeMap::new();
    set.insert("value".to_string(), TypedValue::Text("after".into()));
    let count = rs.update("items", set, &pred).expect("valid update must succeed");
    assert_eq!(count, 1);
}

// ── query_projected: projected-read injection also rejected ───────────
// The projected-read path is guarded too; this keeps it covered.

#[test]
fn query_projected_rejects_injected_column_name() {
    let storage = injection_test_storage();
    let rs = Storage::row_store(&storage);
    let err = rs
        .query_projected("items", &["id\"; DROP TABLE items; --"], None, &[], None, None)
        .unwrap_err();
    assert!(matches!(err, StorageError::InvalidIdentifier { .. }));
}
