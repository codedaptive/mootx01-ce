use crate::with_indices_dropped_support::*;
use persistence_kit::{Column, IndexDeclaration, IsolationLevel, SqliteStorage, Storage, StorageError, StoragePredicate};
use rusqlite::OpenFlags;









#[test]
fn open_existing_declares_indices() {
    let path = scratch_path();
    open_storage(&path).close().unwrap();
    let storage = SqliteStorage::new(config(&path)).unwrap();
    storage.open_existing(&schema()).unwrap();
    storage.with_indices_dropped(&[A], &mut || {
        assert!(index_sql(&path, A).is_none());
        Ok(())
    }).unwrap();
    assert!(index_sql(&path, A).is_some());
}



#[test]
fn recreates_a_partial_index() {
    let path = scratch_path();
    let storage = SqliteStorage::new(config(&path)).unwrap();
    let mut declaration = schema();
    declaration.indices = vec![IndexDeclaration::new(A, "items", vec!["a".into()])
        .with_predicate(StoragePredicate::IsNotNull(Column::new("items", "a")))];
    storage.open(&declaration).unwrap();
    let before = index_sql(&path, A).unwrap();
    assert_eq!(before, "CREATE INDEX \"idx_a\" ON \"items\" (\"a\") WHERE \"a\" IS NOT NULL");
    storage.with_indices_dropped(&[A], &mut || {
        assert!(index_sql(&path, A).is_none());
        Ok(())
    }).unwrap();
    assert_eq!(index_sql(&path, A).as_deref(), Some(before.as_str()));
}
