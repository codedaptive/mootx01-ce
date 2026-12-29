// codechi:test zit
//! Blob changes are delivered; a subscriber sees only changes after it observes.

use crate::common::TestDatabase;
use persistence_kit::{
    BlobEvent, EstateCacheConfig, IsolationLevel, Storage, StorageEvent, StorageResult, StorageTransaction,
};
use uuid::Uuid;
use super::support::*;

/// G5. A blob put and a blob delete are both delivered, in order, with the put
/// carrying its bytes and the delete carrying none.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_blob_put_and_delete_are_delivered() {
    let Some(db) = TestDatabase::from_env("postgres_blob_put_and_delete_are_delivered") else {
        return;
    };
    let storage = open_storage(&db, EstateCacheConfig::disabled());
    let blobs = storage.observer().observe_blobs();

    storage
        .blob_store()
        .put("h1", b"payload")
        .expect("put the blob");
    storage.blob_store().delete("h1").expect("delete the blob");

    let put = next_blob(&blobs);
    assert_eq!(put.key, "h1", "the put names its key");
    assert_eq!(put.event, BlobEvent::Put, "the first change is the put");
    assert_eq!(
        put.bytes.as_deref(),
        Some(&b"payload"[..]),
        "a put carries its bytes"
    );

    let deleted = next_blob(&blobs);
    assert_eq!(deleted.key, "h1", "the delete names its key");
    assert_eq!(deleted.event, BlobEvent::Delete, "the second change is the delete");
    assert_eq!(deleted.bytes, None, "a delete carries no bytes");
    assert_no_blob(&blobs);
}

/// G6. A blob put inside a transaction whose block fails is rolled back, and its
/// change is never delivered.
#[test]
fn postgres_rolled_back_blob_put_is_not_delivered() {
    let Some(db) = TestDatabase::from_env("postgres_rolled_back_blob_put_is_not_delivered") else {
        return;
    };
    let storage = open_storage(&db, EstateCacheConfig::disabled());
    let blobs = storage.observer().observe_blobs();

    let outcome = storage.transaction(
        IsolationLevel::ReadCommitted,
        &mut |tx: &dyn StorageTransaction| -> StorageResult<()> {
            tx.blob_store().put("h2", b"rolled back")?;
            Err(forced_rollback())
        },
    );
    assert!(outcome.is_err(), "the block error must roll the transaction back");
    assert_no_blob(&blobs);
}

/// G7. A blob subscription made before any write receives the put of a committed
/// transaction.
#[test]
fn postgres_blob_subscribe_first() {
    let Some(db) = TestDatabase::from_env("postgres_blob_subscribe_first") else {
        return;
    };
    let storage = open_storage(&db, EstateCacheConfig::disabled());
    let blobs = storage.observer().observe_blobs();

    storage
        .transaction(
            IsolationLevel::ReadCommitted,
            &mut |tx: &dyn StorageTransaction| -> StorageResult<()> {
                tx.blob_store().put("h3", b"committed")?;
                Ok(())
            },
        )
        .expect("commit the transaction");

    let change = next_blob(&blobs);
    assert_eq!(change.key, "h3", "the committed put is delivered");
    assert_eq!(change.event, BlobEvent::Put, "the change is a put");
    assert_no_blob(&blobs);
}

/// G8. A row write committed before `observe` returns is not delivered; a write
/// committed after it is.
// slow: live PostgreSQL test: it creates a database of its own on the test server, and each new connection incurs a SCRAM login on a SCRAM-configured server.
#[test]
fn postgres_subscribe_first_delivers_only_changes_after_observe() {
    let Some(db) =
        TestDatabase::from_env("postgres_subscribe_first_delivers_only_changes_after_observe")
    else {
        return;
    };
    let storage = open_storage(&db, EstateCacheConfig::disabled());
    let committed_before = Uuid::new_v4();
    storage
        .transaction(
            IsolationLevel::ReadCommitted,
            &mut |tx: &dyn StorageTransaction| -> StorageResult<()> {
                tx.row_store()
                    .insert("items", items_row(committed_before, "before"))
                    .map(|_| ())?;
                Ok(())
            },
        )
        .expect("commit before observe");

    let rx = storage
        .observer()
        .observe("items", items_events())
        .expect("observe items");
    assert_no_change(&rx);

    let committed_after = Uuid::new_v4();
    storage
        .transaction(
            IsolationLevel::ReadCommitted,
            &mut |tx: &dyn StorageTransaction| -> StorageResult<()> {
                tx.row_store()
                    .insert("items", items_row(committed_after, "after"))
                    .map(|_| ())?;
                Ok(())
            },
        )
        .expect("commit after observe");

    let change = next_change(&rx);
    assert_eq!(
        (change.event, change.row_key),
        (StorageEvent::Insert, Some(committed_after)),
        "the first change delivered is the write committed after observe"
    );
    assert_no_change(&rx);
}
