// codechi:test zit
//! `append_rows` notifications on SQLite: once per row after its commit, keyed by `row_id`, none on rollback.

use persistence_kit::{ColumnDeclaration, IsolationLevel, StorageEvent, TypedValue};
use std::collections::{BTreeMap, BTreeSet};
use uuid::Uuid;

use super::support::{
    Backend, dataset_rows, drained, fixture, rolled_back, sqlite_with_dataset,
};

// ─── Dataset rows (SQLite) ──────────────────────────────────────────────────
//
// `append_rows` reports one insert per row through the same commit buffer as a row-store
// write: once, after the commit, and not at all when the batch or its enclosing
// block rolls back. The InMemory dataset store keeps its own state with
// no observer, so these cases run on SQLite only (PERSISTENCEKIT_SPEC B-2a).

#[test]
fn append_rows_notifies_once_per_row_after_its_commit() {
    let (fx, id, rx) = sqlite_with_dataset();
    fx.storage.dataset_store().unwrap().append_rows(id, &dataset_rows(&["a", "b", "c"])).unwrap();
    assert_eq!(rx.try_iter().count(), 3, "one insert notification per appended row");
}

/// A dataset row with a `row_id` UUID column notifies with that key, for an undeclared table.
#[test]
fn append_rows_notification_carries_the_row_id_key() {
    let fx = fixture(Backend::Sqlite);
    let id = Uuid::new_v4();
    fx.storage
        .dataset_store()
        .unwrap()
        .create_dataset(
            id,
            &persistence_kit::dataset_store::DatasetSchema {
                columns: vec![ColumnDeclaration::uuid("row_id"), ColumnDeclaration::text("v")],
                primary_key_column: Some("row_id".into()),
            },
            &[],
        )
        .unwrap();
    let rx = fx
        .storage
        .observer()
        .observe(&persistence_kit::dataset_store::dataset_table_name(id), BTreeSet::from([StorageEvent::Insert]))
        .unwrap();
    let key = Uuid::new_v4();
    fx.storage
        .dataset_store()
        .unwrap()
        .append_rows(id, &[BTreeMap::from([
            ("row_id".to_string(), TypedValue::Uuid(key)),
            ("v".to_string(), TypedValue::Text("v".into())),
        ])])
        .unwrap();
    assert_eq!(drained(&rx), vec![key]);
}

#[test]
fn append_rows_inside_a_block_notifies_only_after_the_outer_commit() {
    let (fx, id, rx) = sqlite_with_dataset();
    let storage = fx.storage.clone();
    let mut early = 0;
    fx.storage
        .transaction(IsolationLevel::Serializable, &mut |_| {
            storage.dataset_store()?.append_rows(id, &dataset_rows(&["a", "b"]))?;
            early = rx.try_iter().count();
            Ok(())
        })
        .unwrap();
    assert_eq!(early, 0, "notifications delivered before the outer commit");
    assert_eq!(rx.try_iter().count(), 2, "one notification per row after the commit");
}

#[test]
fn append_rows_rolled_back_notifies_nothing() {
    let (fx, id, rx) = sqlite_with_dataset();
    let storage = fx.storage.clone();
    let result = fx.storage.transaction(IsolationLevel::Serializable, &mut |_| {
        storage.dataset_store()?.append_rows(id, &dataset_rows(&["a", "b"]))?;
        Err(rolled_back())
    });
    assert!(result.is_err());
    // A failing batch (duplicate key on its second row) rolls back on its own.
    let failing = fx.storage.dataset_store().unwrap().append_rows(id, &dataset_rows(&["x", "x"]));
    assert!(failing.is_err());
    assert_eq!(rx.try_iter().count(), 0, "observers saw rolled-back dataset rows");
}
