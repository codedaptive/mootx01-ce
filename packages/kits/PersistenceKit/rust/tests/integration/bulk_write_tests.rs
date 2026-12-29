// bulk_write_tests.rs
//
// `Storage::with_bulk_writes` on SQLite: the truncating checkpoint that closes the outermost bracket waits
// for another thread's open transaction instead of running under it or failing, then truncates the log and
// leaves that transaction's row committed. It opens a real SQLite file and drives WAL concurrency between
// two threads, so it is an integration test. The panic-unwind part of the bulk-write contract is in
// tests/integration/bulk_write_unwind_tests.rs; the rest is in tests/bulk_write_tests.rs.

#![cfg(feature = "test-support")]

use persistence_kit::{
    BackendConfiguration, ColumnDeclaration, EstateConfiguration, IsolationLevel,
    SchemaDeclaration, SqliteStorage, Storage, TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use uuid::Uuid;

use crate::common::{ScratchDir, Scratched};

/// An estate path in a scratch directory of its own, removed when the
/// returned guard drops (pass or fail).
fn scratch_path() -> Scratched<String> {
    let dir = ScratchDir::new("pk-bulkwrite");
    Scratched::new(dir.file("estate.sqlite"), dir)
}

fn open_storage(path: &str) -> SqliteStorage {
    let storage = SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    ))
    .expect("open sqlite storage");
    storage
        .open(&SchemaDeclaration::new(
            "BulkWriteTestKit",
            1,
            vec![TableDeclaration::new(
                "bulk",
                vec![ColumnDeclaration::text("row_id"), ColumnDeclaration::text("payload")],
                vec!["row_id".to_string()],
            )],
        ))
        .expect("open schema");
    storage
}

fn wal_bytes(path: &str) -> u64 {
    std::fs::metadata(format!("{path}-wal")).map(|m| m.len()).unwrap_or(0)
}

#[cfg(feature = "test-support")]
#[test]
fn bulk_exit_checkpoint_waits_for_another_tasks_open_transaction() {
    use std::sync::{mpsc, Arc};
    use std::thread;

    let path = scratch_path();
    let storage = Arc::new(open_storage(&path));
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let writer_storage = Arc::clone(&storage);
    let writer = thread::spawn(move || {
        writer_storage.transaction(IsolationLevel::Serializable, &mut |tx| {
            tx.row_store().insert("bulk", BTreeMap::from([
                ("row_id".to_string(), TypedValue::Text("row-1".to_string())),
                ("payload".to_string(), TypedValue::Text("committed".to_string())),
            ]))?;
            entered_tx.send(()).expect("signal transaction entered");
            release_rx.recv().expect("release transaction");
            Ok(())
        })
    });
    entered_rx.recv().expect("transaction entered");

    let (result_tx, result_rx) = mpsc::channel();
    let bulk_storage = Arc::clone(&storage);
    let bulk = thread::spawn(move || {
        let result = bulk_storage.with_bulk_writes(&mut || Ok(()));
        result_tx.send(result).expect("bulk result receiver remains available");
    });
    let early_result = loop {
        if storage.gate_waiter_count() == 1 {
            break None;
        }
        match result_rx.try_recv() {
            Ok(result) => break Some(result),
            Err(mpsc::TryRecvError::Empty) => thread::yield_now(),
            Err(mpsc::TryRecvError::Disconnected) => break None,
        }
    };

    release_tx.send(()).expect("release writer");
    writer.join().expect("writer thread panicked").expect("transaction commits");
    let result = early_result.unwrap_or_else(|| result_rx.recv().expect("bulk result"));
    bulk.join().expect("bulk thread panicked");

    assert!(result.is_ok(), "bulk exit failed: {result:?}");
    assert_eq!(storage.bulk_write_checkpoint_count(), 1, "bulk result: {result:?}");
    assert_eq!(wal_bytes(&path), 0, "bulk result: {result:?}");
    let rows = storage.row_store().query("bulk", None, &[], None, None)
        .unwrap_or_else(|error| panic!("row query failed: {error:?}; bulk result: {result:?}"));
    assert_eq!(rows.len(), 1, "bulk result: {result:?}");
    assert_eq!(rows[0].get("row_id"), Some(&TypedValue::Text("row-1".to_string())), "bulk result: {result:?}");
    assert_eq!(rows[0].get("payload"), Some(&TypedValue::Text("committed".to_string())), "bulk result: {result:?}");
}
