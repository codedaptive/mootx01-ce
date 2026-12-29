// codechi:test zit
//! Row and blob change notifications are isolated from rolled-back transactions.

use persistence_kit::error::StorageError;
use persistence_kit::observer::{BlobChange, BlobEvent, StorageEvent};
use persistence_kit::storage::{IsolationLevel, Storage};
use std::collections::BTreeSet;
use std::sync::mpsc::TryRecvError;
use uuid::Uuid;

use super::support::*;
use super::support_blob::*;

// ─────────────────────────────────────────────────────────────────
// InMemory row-change notification isolation
// ─────────────────────────────────────────────────────────────────

/// A row inserted inside a rolled-back transaction must not deliver a row
/// change event to observers. The hub must stay silent for rolled-back writes.
#[test]
fn rolled_back_row_insert_does_not_notify() {
    let storage = make_storage();
    open_simple_schema(&storage);

    // Subscribe BEFORE the transaction.
    let observer = storage.observer();
    let rx = observer
        .observe("items", BTreeSet::from([StorageEvent::Insert]))
        .expect("subscribe");

    let id = Uuid::new_v4();
    let result = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        let row_store = txn.row_store();
        row_store.insert("items", simple_row(id, "ghost"))?;
        Err(StorageError::BackendError { underlying: "forced rollback".into() })
    });
    assert!(result.is_err(), "transaction should return the forced error");

    // No event must have arrived.
    match rx.try_recv() {
        Err(std::sync::mpsc::TryRecvError::Empty) => {} // correct
        Ok(event) => panic!(
            "Row observer received an event for a rolled-back transaction: {:?}", event
        ),
        Err(e) => panic!("Channel error: {:?}", e),
    }

    // The row must not be readable after rollback.
    let rows = storage
        .row_store()
        .query("items", None, &[], None, None)
        .expect("query after rollback");
    assert!(rows.is_empty(), "rolled-back row must not be readable");
}

/// A row inserted in a committed transaction MUST deliver a row change event.
#[test]
fn committed_row_insert_notifies() {
    let storage = make_storage();
    open_simple_schema(&storage);

    let observer = storage.observer();
    let rx = observer
        .observe("items", BTreeSet::from([StorageEvent::Insert]))
        .expect("subscribe");

    let id = Uuid::new_v4();
    storage
        .transaction(IsolationLevel::Serializable, &mut |txn| {
            txn.row_store().insert("items", simple_row(id, "real"))?;
            Ok(())
        })
        .expect("committed transaction must succeed");

    match rx.try_recv() {
        Ok(_) => {} // correct — event arrived
        Err(std::sync::mpsc::TryRecvError::Empty) => panic!(
            "No row event emitted after committed transaction"
        ),
        Err(e) => panic!("Channel error: {:?}", e),
    }
}

// ─────────────────────────────────────────────────────────────────
// Blob-change notification isolation (SQLite and InMemory)
// ─────────────────────────────────────────────────────────────────

/// A blob put inside a rolled-back transaction must not deliver a blob event
/// to blob observers, and must not be readable afterwards. Both backends.
/// Swift twin: `rolledBackBlobWriteDoesNotFireObserver`.
#[test]
fn rolled_back_blob_write_does_not_fire_observer() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        let rx = fx.storage.observer().observe_blobs();

        let key = format!("blob-notify/rolled-back/{}", Uuid::new_v4());
        let result = fx.storage.transaction(IsolationLevel::Serializable, &mut |txn| {
            txn.blob_store().put(&key, &[0xDE, 0xAD])?;
            Err(StorageError::BackendError { underlying: "forced rollback".into() })
        });
        assert!(result.is_err(), "{backend:?}: the transaction must return the forced error");

        assert_no_blob_change(&rx, backend, "put");

        let stored = fx
            .storage
            .blob_store()
            .get(&key)
            .unwrap_or_else(|e| panic!("{backend:?}: get after rollback failed: {e:?}"));
        assert!(stored.is_none(), "{backend:?}: rolled-back blob must not be readable");
    }
}

/// A blob put in a committed transaction must deliver a blob event carrying its
/// key once the commit has returned. Both backends. Swift twin:
/// `committedBlobWriteFiresObserver`.
#[test]
fn committed_blob_write_fires_observer() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        let rx = fx.storage.observer().observe_blobs();

        let key = format!("blob-notify/committed/{}", Uuid::new_v4());
        fx.storage
            .transaction(IsolationLevel::Serializable, &mut |txn| {
                txn.blob_store().put(&key, &[0xAB, 0xCD])?;
                Ok(())
            })
            .unwrap_or_else(|e| panic!("{backend:?}: committed transaction failed: {e:?}"));

        match rx.try_recv() {
            Ok(event) => {
                assert_eq!(event.key, key, "{backend:?}: blob event must carry the correct key");
                assert_eq!(event.event, BlobEvent::Put, "{backend:?}: committed put must be a Put event");
            }
            Err(TryRecvError::Empty) => {
                panic!("{backend:?}: no blob event emitted after committed transaction")
            }
            Err(TryRecvError::Disconnected) => {
                panic!("{backend:?}: blob observer is disconnected, so no blob event can arrive")
            }
        }
    }
}

/// A blob deleted inside a rolled-back transaction must not deliver a delete
/// event, and the blob must still be readable afterwards. Both backends. Swift
/// twin: `rolledBackBlobDeleteDoesNotFireObserver`.
#[test]
fn rolled_back_blob_delete_does_not_fire_observer() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        // Seed the blob before subscribing: that put cannot reach the receiver.
        let key = format!("blob-notify/rolled-back-delete/{}", Uuid::new_v4());
        fx.storage
            .blob_store()
            .put(&key, &[0xFF])
            .unwrap_or_else(|e| panic!("{backend:?}: seed blob put failed: {e:?}"));
        let rx = fx.storage.observer().observe_blobs();

        let result = fx.storage.transaction(IsolationLevel::Serializable, &mut |txn| {
            txn.blob_store().delete(&key)?;
            Err(StorageError::BackendError { underlying: "forced rollback".into() })
        });
        assert!(result.is_err(), "{backend:?}: the transaction must return the forced error");

        assert_no_blob_change(&rx, backend, "delete");

        let stored = fx
            .storage
            .blob_store()
            .get(&key)
            .unwrap_or_else(|e| panic!("{backend:?}: get after rollback failed: {e:?}"));
        assert_eq!(stored, Some(vec![0xFF]), "{backend:?}: rolled-back delete must leave the blob readable");
    }
}

/// A blob deleted in a committed transaction must deliver exactly one delete
/// event, carrying its key and no bytes, once the commit has returned. Both
/// backends. Swift twin: `committedBlobDeleteFiresObserver`.
#[test]
fn committed_blob_delete_fires_observer() {
    for backend in BACKENDS {
        let fx = fixture(backend);
        // Seed the blob before subscribing: that put cannot reach the receiver.
        let key = format!("blob-notify/committed-delete/{}", Uuid::new_v4());
        fx.storage
            .blob_store()
            .put(&key, &[0xFF])
            .unwrap_or_else(|e| panic!("{backend:?}: seed blob put failed: {e:?}"));
        let rx = fx.storage.observer().observe_blobs();

        fx.storage
            .transaction(IsolationLevel::Serializable, &mut |txn| {
                txn.blob_store().delete(&key)?;
                Ok(())
            })
            .unwrap_or_else(|e| panic!("{backend:?}: committed transaction failed: {e:?}"));

        let changes: Vec<BlobChange> = rx.try_iter().collect();
        assert_eq!(
            changes.len(),
            1,
            "{backend:?}: expected exactly one blob change after the commit, got {changes:?}"
        );
        let change = &changes[0];
        assert_eq!(change.key, key, "{backend:?}: blob change must carry the deleted key");
        assert_eq!(change.event, BlobEvent::Delete, "{backend:?}: committed delete must be a Delete event");
        assert!(change.bytes.is_none(), "{backend:?}: a delete carries no bytes, got {:?}", change.bytes);
    }
}
