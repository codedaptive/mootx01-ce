//! A disk-full failure in the pre-read of an upsert or an observed update ends the transaction, and the write is refused.

#![cfg(feature = "test-support")]

use crate::common::{self, Scratched};
use persistence_kit::{
    Column, ColumnDeclaration, IsolationLevel, SchemaDeclaration, SqliteStorage, Storage,
    StorageError, StorageEvent, StoragePredicate, TableDeclaration, TypedValue,
};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

fn fixture() -> Scratched<SqliteStorage> {
    let storage = common::uncached_sqlite_storage!();
    storage.open(&SchemaDeclaration::new(
        "transaction-ended", 1, vec![TableDeclaration::new(
            "items",
            vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("val")],
            vec!["id".to_owned()],
        )],
    )).unwrap();
    storage
}

/// The pre-read of an upsert fails as a full disk does and the upsert
/// propagates that error. SQLite has rolled the transaction back, so the
/// write gate maps the failure to TransactionEnded and nothing commits.
#[test]
fn upsert_pre_read_failure_refuses_the_write_after_transaction_ends() {
    let storage = fixture();
    let upserted = Uuid::new_v4();
    let result = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        txn.row_store().insert("items", BTreeMap::from([
            ("id".into(), TypedValue::Uuid(Uuid::new_v4())),
            ("val".into(), TypedValue::Text("v".into())),
        ]))?;
        storage.inject_disk_full_at_next_pre_read();
        txn.row_store().upsert("items", BTreeMap::from([
            ("id".into(), TypedValue::Uuid(upserted)),
            ("val".into(), TypedValue::Text("u".into())),
        ]), &["id".into()])?;
        Ok(())
    });
    assert!(matches!(result, Err(StorageError::TransactionEnded { .. })), "got {result:?}");
    assert_eq!(storage.row_store().count("items", None).unwrap(), 0,
        "neither the earlier insert nor the upsert is committed");
}

/// An upsert with no conflict columns does no pre-read and leaves the seam
/// armed for the next pre-read, as Swift's fetchRowByConflictColumns does.
#[test]
fn upsert_without_conflict_columns_leaves_the_pre_read_seam_armed() {
    let storage = fixture();
    storage.inject_disk_full_at_next_pre_read();
    let result = storage.row_store().upsert("items", BTreeMap::from([
        ("id".into(), TypedValue::Uuid(Uuid::new_v4())),
        ("val".into(), TypedValue::Text("x".into())),
    ]), &[]);
    assert!(result.is_ok(), "got {result:?}");

    let result = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        txn.row_store().upsert("items", BTreeMap::from([
            ("id".into(), TypedValue::Uuid(Uuid::new_v4())),
            ("val".into(), TypedValue::Text("x".into())),
        ]), &["id".into()])?;
        Ok(())
    });
    assert!(matches!(result, Err(StorageError::TransactionEnded { .. })), "got {result:?}");
    assert_eq!(storage.row_store().count("items", None).unwrap(), 1);
}

/// An update's changed-columns pre-read fails as a full disk does. The
/// write gate maps the thrown failure to TransactionEnded when SQLite has
/// rolled the transaction back, and no UPDATE commits on its own.
#[test]
fn update_pre_read_failure_refuses_the_update_after_transaction_ends() {
    let storage = fixture();
    let id = Uuid::new_v4();
    storage.row_store().insert("items", BTreeMap::from([
        ("id".into(), TypedValue::Uuid(id)),
        ("val".into(), TypedValue::Text("a".into())),
    ])).unwrap();
    // An update subscriber keeps the update on the path that pre-reads.
    let updates = storage.observer().observe("items", BTreeSet::from([StorageEvent::Update])).unwrap();
    let predicate = StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(id));
    let result = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        storage.inject_disk_full_at_next_pre_read();
        txn.row_store().update("items", BTreeMap::from([
            ("val".into(), TypedValue::Text("b".into())),
        ]), &predicate)?;
        Ok(())
    });
    assert!(matches!(result, Err(StorageError::TransactionEnded { .. })), "got {result:?}");
    let rows = storage.row_store().query("items", Some(&predicate), &[], Some(1), None).unwrap();
    assert_eq!(rows.first().and_then(|row| row.get("val")), Some(&TypedValue::Text("a".into())),
        "the update must not commit on its own");
    drop(updates);
}
