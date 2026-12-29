// codechi:test rit
use crate::common::{uncached_sqlite_storage, ScratchDir};
use persistence_kit::dataset_store::DatasetSchema;
use persistence_kit::{AuditEvent, BackendConfiguration, ColumnDeclaration, EstateConfiguration, IsolationLevel, SchemaDeclaration, SqliteStorage, Storage, StorageError, TableDeclaration, TypedValue};
use std::collections::BTreeMap;
use substrate_types::hlc::HLC;
use uuid::Uuid;

#[test]
fn read_snapshot() {
    let storage = uncached_sqlite_storage!();
    let schema = SchemaDeclaration::new("SnapshotKit", 1, vec![TableDeclaration::new(
        "items", vec![ColumnDeclaration::text("id")], vec!["id".into()],
    )]);
    storage.open(&schema).unwrap();
    storage.row_store().insert("items", BTreeMap::from([("id".into(), TypedValue::Text("seed".into()))])).unwrap();
    let dataset = Uuid::new_v4();
    let dataset_schema = DatasetSchema { columns: vec![ColumnDeclaration::text("name")], primary_key_column: Some("name".into()) };
    let event = AuditEvent {
        event_id: Uuid::new_v4(), estate_uuid: Uuid::new_v4(), row_id: Uuid::new_v4(),
        hlc: HLC { physical_time: 1_700_000_000_000, logical_count: 0, node_id: 7 },
        verb: "store".into(), before_adjective: None, before_operational: None, before_provenance: None,
        after_adjective: 1, after_operational: 2, after_provenance: 3, before_lattice_anchor: None,
        after_lattice_anchor: 0, before_lattice_qid: None, after_lattice_qid: 0, actor: "test".into(), reason: None,
    };
    storage.read_snapshot(&mut |tx| {
        assert_eq!(tx.row_store().count("items", None)?, 1);
        let row = BTreeMap::from([("id".into(), TypedValue::Text("refused".into()))]);
        for result in [tx.row_store().insert("items", row.clone()), storage.row_store().insert("items", row)] {
            assert!(matches!(result, Err(StorageError::BackendError { underlying }) if underlying == "write: refused inside a read snapshot"));
        }
        let new_schema = SchemaDeclaration::new("OtherKit", 1, vec![TableDeclaration::new(
            "new_table", vec![ColumnDeclaration::text("id")], vec!["id".into()],
        )]);
        let results = [
            storage.blob_store().put("refused", b"data"),
            storage.audit_log().append(event.clone()),
            storage.open(&new_schema),
            storage.migrate(&new_schema),
            storage.dataset_store()?.create_dataset(dataset, &dataset_schema, &[]),
        ];
        for result in results {
            assert!(matches!(result, Err(StorageError::BackendError { underlying }) if underlying.ends_with(": refused inside a read snapshot")));
        }
        storage.open_existing(&schema)?;
        assert!(matches!(storage.transaction(IsolationLevel::Serializable, &mut |_| Ok(())), Err(StorageError::TransactionConflict { .. })));
        assert!(matches!(storage.read_snapshot(&mut |_| Ok(())), Err(StorageError::TransactionConflict { .. })));
        Ok(())
    }).unwrap();
    assert_eq!(storage.row_store().count("items", None).unwrap(), 1);
    assert_eq!(storage.blob_store().get("refused").unwrap(), None);
    assert_eq!(storage.audit_log().count().unwrap(), 0);
    assert!(!storage.table_exists("new_table").unwrap());
    assert!(storage.dataset_store().unwrap().query_rows(dataset, None, &[], None, None, None).is_err());
    storage.transaction(IsolationLevel::Serializable, &mut |tx| {
        assert!(matches!(storage.read_snapshot(&mut |_| Ok(())), Err(StorageError::TransactionConflict { .. })));
        tx.row_store().insert("items", BTreeMap::from([("id".into(), TypedValue::Text("committed".into()))])).map(|_| ())
    }).unwrap();
    let error = storage.read_snapshot(&mut |_| Err(StorageError::BackendError { underlying: "block failure".into() }));
    assert_eq!(error, Err(StorageError::BackendError { underlying: "block failure".into() }));
    storage.transaction(IsolationLevel::Serializable, &mut |tx| {
        tx.row_store().insert("items", BTreeMap::from([("id".into(), TypedValue::Text("after".into()))])).map(|_| ())
    }).unwrap();
    assert_eq!(storage.row_store().count("items", None).unwrap(), 3);
}

#[test]
fn read_snapshot_before_activation_leaves_file_unchanged() {
    let dir = ScratchDir::new("snapshot-admission");
    let path = dir.file("estate.sqlite");
    let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite { path: path.clone(), busy_timeout_secs: 5.0 });
    let schema = SchemaDeclaration::new("SnapshotKit", 1, vec![TableDeclaration::new(
        "items", vec![ColumnDeclaration::text("id")], vec!["id".into()],
    )]);
    let storage = SqliteStorage::new(config.clone()).unwrap();
    storage.open(&schema).unwrap();
    storage.row_store().insert("items", BTreeMap::from([("id".into(), TypedValue::Text("seed".into()))])).unwrap();
    storage.close().unwrap();
    drop(storage);
    let before = std::fs::read(&path).unwrap();
    let admitted = SqliteStorage::admit(config).unwrap().unwrap();
    admitted.open_existing(&schema).unwrap();
    admitted.read_snapshot(&mut |tx| {
        assert_eq!(tx.row_store().count("items", None)?, 1);
        Ok(())
    }).unwrap();
    drop(admitted);
    assert_eq!(std::fs::read(&path).unwrap(), before);
}

#[cfg(feature = "test-support")]
#[test]
fn foreign_write_waits_for_read_snapshot() {
    use std::sync::{mpsc, Arc};
    use std::thread;
    let dir = ScratchDir::new("snapshot-foreign-write");
    let mut config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
        path: dir.file("estate.sqlite"), busy_timeout_secs: 5.0,
    });
    config.cache_config = persistence_kit::EstateCacheConfig::disabled();
    let storage = Arc::new(SqliteStorage::new(config).unwrap());
    storage.open(&SchemaDeclaration::new("SnapshotKit", 1, vec![TableDeclaration::new(
        "items", vec![ColumnDeclaration::text("id")], vec!["id".into()],
    )])).unwrap();
    let (start_tx, start_rx) = mpsc::channel();
    let (done_tx, done_rx) = mpsc::channel();
    let writer = storage.clone();
    let thread = thread::spawn(move || {
        start_rx.recv().unwrap();
        let result = writer.row_store().insert("items", BTreeMap::from([("id".into(), TypedValue::Text("later".into()))]));
        done_tx.send(result).unwrap();
    });
    storage.read_snapshot(&mut |tx| {
        assert_eq!(tx.row_store().count("items", None)?, 0);
        start_tx.send(()).unwrap();
        while storage.gate_waiter_count() == 0 { thread::yield_now(); }
        assert!(done_rx.try_recv().is_err());
        assert_eq!(tx.row_store().count("items", None)?, 0);
        Ok(())
    }).unwrap();
    done_rx.recv().unwrap().unwrap();
    thread.join().unwrap();
    assert_eq!(storage.row_store().count("items", None).unwrap(), 1);
}
