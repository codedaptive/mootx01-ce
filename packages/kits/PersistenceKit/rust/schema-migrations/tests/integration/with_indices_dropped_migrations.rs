use crate::next_version_schema::next_version_schema;
use crate::with_indices_dropped_support::*;
use persistence_kit::{IsolationLevel, Migration, SchemaDeclaration, SchemaOperation, SqliteStorage, Storage, StorageError};
use rusqlite::OpenFlags;

#[test]
fn a_crash_inside_the_window_heals_at_the_next_writer_open() {
    let path = scratch_path();
    open_storage(&path).close().expect("close initial writer");
    raw(&path, OpenFlags::SQLITE_OPEN_READ_WRITE).execute_batch("DROP INDEX idx_a").expect("simulate crash window");
    assert!(index_sql(&path, A).is_none());
    let storage = open_storage(&path);
    crate::admitted::sqlite(&storage, &next_version_schema()).unwrap();
    assert_eq!(index_sql(&path, A).as_deref(), Some("CREATE INDEX \"idx_a\" ON \"items\" (\"a\")"));
    storage.close().expect("close reopened writer");
}

#[test]
fn open_existing_registration_survives_rollback() {
    let path = scratch_path();
    let storage = SqliteStorage::new(config(&path)).unwrap();
    storage.open(&migration_schema(1, None)).unwrap();
    let result = storage.transaction(IsolationLevel::Serializable, &mut |_| {
        crate::admitted::sqlite(&storage, &migration_schema(2, Some("a")))?;
        storage.open_existing(&migration_schema(2, Some("a")))?;
        Err(body_error())
    });
    assert!(matches!(result, Err(StorageError::InvalidQuery { detail }) if detail == "body failure"));
    assert!(index_sql(&path, A).is_none());
    let window = storage.with_indices_dropped(&[A], &mut || Ok(()));
    assert!(window.is_ok(), "open_existing registered index: {window:?}");
    assert_eq!(index_sql(&path, A).as_deref(), Some("CREATE INDEX \"idx_a\" ON \"items\" (\"a\")"));
}

#[test]
fn open_existing_same_name_declaration_survives_rollback() {
    let path = scratch_path();
    let storage = SqliteStorage::new(config(&path)).unwrap();
    storage.open(&migration_schema(1, None)).unwrap();
    let result = storage.transaction(IsolationLevel::Serializable, &mut |_| {
        crate::admitted::sqlite(&storage, &migration_schema(2, Some("a")))?;
        storage.open_existing(&migration_schema(2, Some("b")))?;
        Err(body_error())
    });
    assert!(matches!(result, Err(StorageError::InvalidQuery { detail }) if detail == "body failure"));
    let window = storage.with_indices_dropped(&[A], &mut || Ok(()));
    assert!(window.is_ok(), "open_existing registered index: {window:?}");
    assert_eq!(index_sql(&path, A).as_deref(), Some("CREATE INDEX \"idx_a\" ON \"items\" (\"b\")"));
}

#[test]
fn rollback_unregisters_an_index_declared_inside_the_transaction() {
    let path = scratch_path();
    let storage = SqliteStorage::new(config(&path)).unwrap();
    storage.open(&migration_schema(1, None)).unwrap();
    let result = storage.transaction(IsolationLevel::Serializable, &mut |_| {
        crate::admitted::sqlite(&storage, &migration_schema(2, Some("a")))?;
        Err(body_error())
    });
    assert!(matches!(result, Err(StorageError::InvalidQuery { detail }) if detail == "body failure"));
    let result = storage.with_indices_dropped(&[A], &mut || Ok(()));
    assert!(matches!(result, Err(StorageError::InvalidQuery { detail })
        if detail == "with_indices_dropped: index \"idx_a\" is not declared on this storage"));
}

#[test]
fn migrate_heals_a_crashed_away_index() {
    let path = scratch_path();
    open_storage(&path).close().unwrap();
    raw(&path, OpenFlags::SQLITE_OPEN_READ_WRITE).execute_batch("DROP INDEX idx_a").unwrap();
    assert!(index_sql(&path, A).is_none());
    let storage = SqliteStorage::new(config(&path)).unwrap();
    crate::admitted::sqlite(&storage, &next_version_schema()).unwrap();
    assert_eq!(index_sql(&path, A).as_deref(), Some("CREATE INDEX \"idx_a\" ON \"items\" (\"a\")"));
}

#[test]
fn a_declared_index_whose_table_a_later_migration_dropped_reports_the_recreate_failure() {
    let path = scratch_path();
    let storage = open_storage(&path);
    let mut dropped = SchemaDeclaration::new("indices_dropped", 2, vec![]);
    dropped.migrations = vec![Migration {
        from_version: 1, to_version: 2,
        operations: vec![SchemaOperation::DropTable { name: "items".into() }],
    }];
    crate::admitted::sqlite(&storage, &dropped).unwrap();
    let mut ran = false;
    let result = storage.with_indices_dropped(&[A], &mut || { ran = true; Ok(()) });
    assert!(ran);
    match result {
        Err(StorageError::BackendError { underlying }) => assert_eq!(underlying,
            "with_indices_dropped: recreate index \"idx_a\" failed: no such table: main.items"),
        other => panic!("expected recreate BackendError, got {other:?}"),
    }
}

#[test]
fn a_window_waiting_on_a_foreign_transaction_validates_after_its_rollback() {
    use std::sync::{mpsc, Arc};
    let path = scratch_path();
    let storage = Arc::new(SqliteStorage::new(config(&path)).unwrap());
    storage.open(&migration_schema(1, None)).unwrap();
    let (registered_tx, registered_rx) = mpsc::channel();
    let writer = Arc::clone(&storage);
    let transaction = std::thread::spawn(move || {
        writer.transaction(IsolationLevel::Serializable, &mut |_| {
            crate::admitted::sqlite(&writer, &migration_schema(2, Some("a")))?;
            registered_tx.send(()).unwrap();
            let mut polls = 0;
            while writer.gate_waiter_count() == 0 && polls < 100_000 {
                std::thread::yield_now();
                polls += 1;
            }
            assert!(writer.gate_waiter_count() > 0, "the window never waited at the write turn");
            Err(body_error())
        })
    });
    registered_rx.recv().unwrap();
    let reader = Arc::clone(&storage);
    let window = std::thread::spawn(move || reader.with_indices_dropped(&[A], &mut || Ok(())));
    assert!(matches!(transaction.join().unwrap(), Err(StorageError::InvalidQuery { detail }) if detail == "body failure"));
    let result = window.join().unwrap();
    assert!(matches!(&result, Err(StorageError::InvalidQuery { detail })
        if detail == "with_indices_dropped: index \"idx_a\" is not declared on this storage"), "{result:?}");
}

#[test]
fn an_admitted_storage_does_not_heal_until_activated() {
    let path = scratch_path();
    open_storage(&path).close().expect("close initial writer");
    raw(&path, OpenFlags::SQLITE_OPEN_READ_WRITE).execute_batch("DROP INDEX idx_a").expect("simulate crash window");
    let storage = SqliteStorage::admit(config(&path)).expect("admit").expect("existing estate");
    storage.open_existing(&schema()).expect("register schema");
    let mut ran = false;
    let result = storage.with_indices_dropped(&[A], &mut || { ran = true; Ok(()) });
    assert!(matches!(&result, Err(StorageError::BackendError { underlying })
        if underlying == "with_indices_dropped: admitted storage is not activated; call activate()"), "{result:?}");
    assert!(!ran);
    assert!(index_sql(&path, A).is_none());
    storage.activate().expect("activate");
    assert!(index_sql(&path, A).is_none(), "activation alone must not heal");
    crate::admitted::sqlite(&storage, &next_version_schema()).expect("migrate to version 2 after activation");
    assert!(index_sql(&path, A).is_some());
}
