//! `with_indices_dropped` on real SQLite: a drop or recreate that fails, and
//! (with `test-support`) the injected failures: a drop that fails, and the ones that end the transaction.
use crate::with_indices_dropped_support::*;
use persistence_kit::{
    Column, IndexDeclaration, Migration, SchemaDeclaration, SchemaOperation, SqliteStorage, Storage,
    StorageError, StoragePredicate, TypedValue,
};
#[cfg(feature = "test-support")]
use persistence_kit::IsolationLevel;
use rusqlite::OpenFlags;
#[cfg(feature = "test-support")]
use std::collections::BTreeMap;

#[test]
fn reports_a_recreate_failure() {
    for block_fails in [false, true] {
        let path = scratch_path();
        let storage = open_storage(&path);
        let result = storage.with_indices_dropped(&[A], &mut || {
            raw(&path, OpenFlags::SQLITE_OPEN_READ_WRITE)
                .execute_batch("CREATE TABLE idx_a (id TEXT)").expect("occupy index name");
            if block_fails { Err(body_error()) } else { Ok(()) }
        });
        match result {
            Err(StorageError::BackendError { underlying }) => {
                let expected = if block_fails {
                    "with_indices_dropped: recreate index \"idx_a\" failed: there is already a table named idx_a; the block failed first: invalid query: body failure"
                } else {
                    "with_indices_dropped: recreate index \"idx_a\" failed: there is already a table named idx_a"
                };
                assert_eq!(underlying, expected);
            }
            other => panic!("expected recreate BackendError, got {other:?}"),
        }
        assert!(index_sql(&path, A).is_none());
    }
}

#[cfg(feature = "test-support")]
#[test]
fn a_failed_drop_recreates_the_names_already_dropped_and_skips_the_block() {
    let path = scratch_path();
    let storage = open_storage(&path);
    assert!(index_sql(&path, A).is_some());
    assert!(index_sql(&path, B).is_some());
    storage.inject_disk_full(2);
    let mut ran = false;
    let result = storage.with_indices_dropped(&[A, B], &mut || {
        ran = true;
        Ok(())
    });
    match result {
        Err(StorageError::BackendError { underlying }) => assert_eq!(
            underlying, "with_indices_dropped: drop index \"idx_b\" failed: database or disk is full (injected)"
        ),
        other => panic!("expected drop BackendError, got {other:?}"),
    }
    assert!(!ran, "the block must not run after a failed drop");
    assert!(index_sql(&path, A).is_some(), "the first index must be recreated");
    assert!(index_sql(&path, B).is_some(), "the failed drop must leave the second index present");
}



#[test]
fn a_create_that_cannot_be_built_reports_its_own_error() {
    let path = scratch_path();
    open_storage(&path).close().unwrap();
    let mut declaration = schema();
    declaration.indices = vec![IndexDeclaration::new(A, "items", vec!["a".into()])
        .with_predicate(StoragePredicate::Eq(Column::new("items", "a"), TypedValue::Float(1.5)))];
    let storage = SqliteStorage::new(config(&path)).unwrap();
    storage.open_existing(&declaration).unwrap();
    let result = storage.with_indices_dropped(&[A], &mut || Ok(()));
    match result {
        Err(StorageError::BackendError { underlying }) => assert_eq!(underlying,
            "with_indices_dropped: recreate index \"idx_a\" failed: invalid query: a literal predicate value must be an integer or text"),
        other => panic!("expected recreate BackendError, got {other:?}"),
    }
}

#[cfg(feature = "test-support")]
#[test]
fn a_drop_that_ends_the_transaction_reports_sqlites_message() {
    let path = scratch_path();
    let storage = open_storage(&path);
    let (mut window, mut later, mut ran) = (None, None, false);
    let transaction = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        storage.fail_next_window_statement();
        window = Some(storage.with_indices_dropped(&[A], &mut || { ran = true; Ok(()) }));
        later = Some(txn.row_store().insert("items", one_row()));
        Ok(())
    });
    assert!(matches!(&window, Some(Err(StorageError::BackendError { underlying }))
        if underlying == "with_indices_dropped: drop index \"idx_a\" failed: no such table: injected_window_statement_failure"), "{window:?}");
    assert!(!ran, "the block must not run after a failed drop");
    assert!(matches!(&later, Some(Err(StorageError::TransactionEnded { detail })) if detail == WRITE_REFUSED), "{later:?}");
    assert!(matches!(&transaction, Err(StorageError::TransactionEnded { detail }) if detail == COMMIT_REFUSED), "{transaction:?}");
    assert_a_fresh_window_drops_and_recreates(&storage, &path);
}

#[cfg(feature = "test-support")]
#[test]
fn a_create_that_ends_the_transaction_reports_sqlites_message() {
    let path = scratch_path();
    let storage = open_storage(&path);
    let (mut window, mut later) = (None, None);
    let transaction = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        window = Some(storage.with_indices_dropped(&[A], &mut || {
            storage.fail_next_window_statement();
            Ok(())
        }));
        later = Some(txn.row_store().insert("items", one_row()));
        Ok(())
    });
    assert!(matches!(&window, Some(Err(StorageError::BackendError { underlying }))
        if underlying == "with_indices_dropped: recreate index \"idx_a\" failed: no such table: injected_window_statement_failure"), "{window:?}");
    assert!(matches!(&later, Some(Err(StorageError::TransactionEnded { detail })) if detail == WRITE_REFUSED), "{later:?}");
    assert!(matches!(&transaction, Err(StorageError::TransactionEnded { detail }) if detail == COMMIT_REFUSED), "{transaction:?}");
    assert_a_fresh_window_drops_and_recreates(&storage, &path);
}

#[cfg(feature = "test-support")]
#[test]
fn count_only_window_steps_refuse_in_an_ended_transaction() {
    let path = scratch_path();
    let storage = open_storage(&path);
    let mut open_result = None;
    let mut close_result = None;
    storage.with_indices_dropped(&[A], &mut || {
        let transaction = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
            close_result = Some(storage.with_indices_dropped(&[A], &mut || {
                storage.inject_disk_full(1);
                let failed = txn.row_store().insert("items", BTreeMap::from([
                    ("id".into(), TypedValue::Text("one".into())),
                ]));
                assert!(failed.is_err());
                open_result = Some(storage.with_indices_dropped(&[A], &mut || Ok(())));
                Ok(())
            }));
            Ok(())
        });
        assert!(matches!(transaction, Err(StorageError::TransactionEnded { .. })));
        Ok(())
    }).unwrap();
    assert!(index_sql(&path, A).is_some());
    assert!(matches!(&open_result, Some(Err(StorageError::BackendError { underlying }))
        if underlying == "with_indices_dropped: drop index \"idx_a\" failed: write refused: the transaction ended underneath its block after a failed statement")
        && matches!(&close_result, Some(Err(StorageError::BackendError { underlying }))
        if underlying == "with_indices_dropped: recreate index \"idx_a\" failed: write refused: the transaction ended underneath its block after a failed statement"),
        "open: {open_result:?}; close: {close_result:?}");
}
