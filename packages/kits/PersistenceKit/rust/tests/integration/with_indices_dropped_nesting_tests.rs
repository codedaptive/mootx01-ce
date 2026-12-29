//! `with_indices_dropped` on real SQLite: nesting with the other brackets and
//! with itself, and (with `test-support`) a window racing a foreign transaction.
use crate::with_indices_dropped_support::*;
use persistence_kit::Storage;
#[cfg(feature = "test-support")]
use persistence_kit::{IsolationLevel, SqliteStorage, StorageError};

#[test]
fn nests_with_bulk_writes_either_way() {
    let path = scratch_path();
    let storage = open_storage(&path);
    storage.with_bulk_writes(&mut || {
        storage.with_indices_dropped(&[A], &mut || {
            assert!(index_sql(&path, A).is_none());
            Ok(())
        })?;
        assert!(index_sql(&path, A).is_some());
        Ok(())
    }).expect("indices inside bulk");
    assert!(index_sql(&path, A).is_some());
    storage.with_indices_dropped(&[A], &mut || {
        storage.with_bulk_writes(&mut || {
            assert!(index_sql(&path, A).is_none());
            Ok(())
        })?;
        assert!(index_sql(&path, A).is_none());
        Ok(())
    }).expect("bulk inside indices");
    assert!(index_sql(&path, A).is_some());
}

#[test]
fn nests_with_deferred_checkpoints_either_way() {
    let path = scratch_path();
    let storage = open_storage(&path);
    storage.with_deferred_checkpoints(1000, &mut || {
        storage.with_indices_dropped(&[A], &mut || {
            assert!(index_sql(&path, A).is_none());
            Ok(())
        })?;
        assert!(index_sql(&path, A).is_some());
        Ok(())
    }).expect("indices inside deferred checkpoints");
    storage.with_indices_dropped(&[A], &mut || {
        storage.with_deferred_checkpoints(1000, &mut || {
            assert!(index_sql(&path, A).is_none());
            Ok(())
        })?;
        assert!(index_sql(&path, A).is_none());
        Ok(())
    }).expect("deferred checkpoints inside indices");
    assert!(index_sql(&path, A).is_some());
}

#[test]
fn nested_windows_keep_an_outer_name_dropped() {
    let path = scratch_path();
    let storage = open_storage(&path);
    storage.with_indices_dropped(&[A], &mut || {
        assert!(index_sql(&path, A).is_none());
        storage.with_indices_dropped(&[A, B], &mut || {
            assert!(index_sql(&path, A).is_none());
            assert!(index_sql(&path, B).is_none());
            Ok(())
        })?;
        assert!(index_sql(&path, A).is_none());
        assert!(index_sql(&path, B).is_some());
        Ok(())
    }).expect("nested windows");
    assert!(index_sql(&path, A).is_some());
    assert!(index_sql(&path, B).is_some());
}
