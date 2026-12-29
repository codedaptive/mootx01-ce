//! `with_indices_dropped` on real SQLite: the refusals made before anything is
//! dropped, and the basic window (drop inside the block, recreate after it).
use crate::with_indices_dropped_support::*;
use persistence_kit::{SqliteStorage, Storage, StorageError, TypedValue};
use rusqlite::OpenFlags;
use std::collections::BTreeMap;

#[test]
fn refuses_an_undeclared_name_before_dropping_anything() {
    let path = scratch_path();
    let storage = open_storage(&path);
    let mut ran = false;
    let result = storage.with_indices_dropped(&[A, "nope"], &mut || { ran = true; Ok(()) });
    assert!(matches!(result, Err(StorageError::InvalidQuery { detail })
        if detail == "with_indices_dropped: index \"nope\" is not declared on this storage"));
    assert!(!ran);
    assert!(index_sql(&path, A).is_some());
}

#[test]
fn refuses_a_unique_index_before_dropping_anything() {
    let path = scratch_path();
    let storage = open_storage(&path);
    let mut ran = false;
    let result = storage.with_indices_dropped(&[A, U], &mut || { ran = true; Ok(()) });
    assert!(matches!(result, Err(StorageError::InvalidQuery { detail })
        if detail == "with_indices_dropped: index \"idx_u\" is UNIQUE; dropping it would let duplicates in"));
    assert!(!ran);
    assert!(index_sql(&path, A).is_some());
    assert!(index_sql(&path, U).is_some());
}

#[test]
fn drops_the_named_index_only_inside_the_block() {
    let path = scratch_path();
    let storage = open_storage(&path);
    let mut ran = false;
    storage.with_indices_dropped(&[A, A], &mut || {
        ran = true;
        assert!(index_sql(&path, A).is_none());
        assert!(index_sql(&path, B).is_some());
        assert!(index_sql(&path, U).is_some());
        Ok(())
    }).expect("drop window");
    assert!(ran);
    assert!(index_sql(&path, A).is_some());
}

#[test]
fn recreates_the_index_after_the_block_succeeds() {
    let path = scratch_path();
    let storage = open_storage(&path);
    storage.with_indices_dropped(&[A], &mut || {
        storage.row_store().insert("items", BTreeMap::from([
            ("id".into(), TypedValue::Text("one".into())),
            ("a".into(), TypedValue::Text("alpha".into())),
            ("b".into(), TypedValue::Text("beta".into())),
            ("u".into(), TypedValue::Text("unique".into())),
        ]))?;
        Ok(())
    }).expect("drop window");
    assert_eq!(index_sql(&path, A).as_deref(), Some("CREATE INDEX \"idx_a\" ON \"items\" (\"a\")"));
    let rows = storage.row_store().query("items", None, &[], None, None).expect("query rows");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].get("a"), Some(&TypedValue::Text("alpha".into())));
}

#[test]
fn recreates_the_index_and_returns_the_blocks_error_when_the_block_fails() {
    let path = scratch_path();
    let storage = open_storage(&path);
    let result = storage.with_indices_dropped(&[A], &mut || Err(body_error()));
    assert!(matches!(result, Err(StorageError::InvalidQuery { detail }) if detail == "body failure"));
    assert_eq!(index_sql(&path, A).as_deref(), Some("CREATE INDEX \"idx_a\" ON \"items\" (\"a\")"));
}
