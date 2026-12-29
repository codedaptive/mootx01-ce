// codechi:test zit
//! Incremental replication tests: blob puts and deletes, live blob events, and blob abort-then-retry.

use super::support::{item_row, make_storage, synthetic_schema};
use crate::incremental_replication::IncrementalReplicationSession;
use crate::replication::{self, ReplicationCursor};
use crate::storage::Storage;
use uuid::Uuid;

// ── Blob propagation via incremental replication ────────────────

/// Blob write propagates on next incremental sync, byte-identical.
#[test]
fn incremental_blob_write_propagates() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let destination = make_storage(&schema);

    // Start session before any blobs exist.
    let session = IncrementalReplicationSession::start(&source, &schema);

    // Put a blob on source — the blob observer delivers a Put event.
    let blob_key = "incremental-blob-key";
    let blob_bytes: Vec<u8> = vec![0xFE, 0xED, 0xFA, 0xCE];
    source.blob_store().put(blob_key, &blob_bytes).expect("put blob");

    // Insert a row so the dirty-set is non-empty; drain both channels.
    source.row_store()
        .upsert("items", item_row(Uuid::new_v4(), 0b0101), &["id".to_string()])
        .expect("upsert");
    session.drain_channels();
    session.drain_blob_channel();

    assert!(session.blob_dirty.count() >= 1,
        "BlobDirtyAccumulator must contain the put event");

    let zero_cursor = ReplicationCursor {
        hlc_watermark: None, rows_written: 0, audit_events_written: 0, blobs_written: 0
    };
    let cursor = session.sync(&source, &destination, zero_cursor)
        .expect("incremental sync failed").cursor;
    assert!(cursor.blobs_written >= 1,
        "Incremental sync must propagate the blob put");

    let actual = destination.blob_store().get(blob_key).expect("get blob")
        .expect("blob must be present at destination");
    assert_eq!(actual, blob_bytes, "Blob must be byte-identical at destination");
}

/// Blob delete propagates on next incremental sync.
#[test]
fn incremental_blob_delete_propagates() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let destination = make_storage(&schema);

    // Pre-populate blob on both source and destination (simulates prior full flush).
    let blob_key = "delete-me-blob";
    let blob_bytes: Vec<u8> = vec![0x11, 0x22, 0x33];
    source.blob_store().put(blob_key, &blob_bytes).expect("put src");
    destination.blob_store().put(blob_key, &blob_bytes).expect("put dst");

    // Start session AFTER pre-population.
    let session = IncrementalReplicationSession::start(&source, &schema);

    // Delete the blob from source.
    source.blob_store().delete(blob_key).expect("delete");

    // Insert a row so the dirty-set is non-empty.
    source.row_store()
        .upsert("items", item_row(Uuid::new_v4(), 0b1010), &["id".to_string()])
        .expect("upsert");
    session.drain_channels();
    session.drain_blob_channel();

    let zero_cursor = ReplicationCursor {
        hlc_watermark: None, rows_written: 0, audit_events_written: 0, blobs_written: 0
    };
    let cursor = session.sync(&source, &destination, zero_cursor)
        .expect("sync failed").cursor;
    assert!(cursor.blobs_written >= 1,
        "Incremental sync must propagate the blob delete");

    let result = destination.blob_store().get(blob_key).expect("get blob");
    assert!(result.is_none(),
        "Deleted blob must be absent from destination after sync");
}

// ── InMemory observer emits real blob events ───────────────────

/// InMemoryStorage delivers real BlobChange events through
/// observe_blobs(). drain_blob_channel() accumulates them into BlobDirtyAccumulator;
/// sync propagates the blob to the destination.
///
/// This proves the observer mechanism is live for the InMemory backend.
/// SQLite and PostgreSQL blob writes use the same BlobObserverHub, with changes buffered
/// inside a transaction until the outer commit succeeds.
#[test]
fn inmemory_observer_delivers_real_blob_events() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let destination = make_storage(&schema);

    // Start session before any blobs are written.
    let session = IncrementalReplicationSession::start(&source, &schema);

    // Put a blob — InMemoryStorage emits the event through BlobObserverHub.
    let blob_key = "real-event-blob";
    let blob_bytes: Vec<u8> = vec![0x10, 0x20, 0x30, 0x40];
    source.blob_store().put(blob_key, &blob_bytes).expect("put blob");

    // Drain the blob channel — must pick up the live event.
    session.drain_blob_channel();

    // BlobDirtyAccumulator must contain the put event — proving the observer
    // delivered a real event rather than a disconnected (no-op) channel.
    assert!(session.blob_dirty.count() >= 1,
        "BlobDirtyAccumulator must contain the put event after drain_blob_channel");

    // Insert a row so the row dirty-set is non-empty.
    source.row_store()
        .upsert("items", item_row(Uuid::new_v4(), 0b0001), &["id".to_string()])
        .expect("upsert");
    session.drain_channels();

    let zero_cursor = ReplicationCursor {
        hlc_watermark: None, rows_written: 0, audit_events_written: 0, blobs_written: 0
    };
    let cursor = session.sync(&source, &destination, zero_cursor)
        .expect("sync failed").cursor;
    assert!(cursor.blobs_written >= 1,
        "Incremental sync must propagate the blob put via real observer events");

    let actual = destination.blob_store().get(blob_key).expect("get")
        .expect("blob must be at destination");
    assert_eq!(actual, blob_bytes, "Blob must be byte-identical at destination");
}

// ── Real-abort restores dirty blob keys alongside row keys ────

/// A real sync failure (nil-bytes Put — fail-loud path in the transaction
/// closure) after blob ops are drained from BlobDirtyAccumulator restores both the
/// row dirty-set and the blob dirty-set before returning the error.
/// A subsequent retry (after fixing the bad entry) replicates the blob.
///
/// This is the blob-side counterpart of the row-side abort-then-retry test.
/// It proves the REAL restore path rather than a manual drain/restore simulation:
///
///   1. Accumulate a real blob put (via InMemory observer + drain_blob_channel).
///   2. Accumulate a real row dirty key.
///   3. Inject a nil-bytes Put for a second key (fail-loud trigger).
///   4. sync() → drains both sets → snapshot_dirty_rows OK → transaction closure
///      hits the nil-bytes Put → BackendError → rollback → catch → restore BOTH
///      dirty_keys and dirty_blobs → return Err.
///   5. After the error: blob_dirty.count() >= 1 (real blob restored), dirty_set.count() >= 1.
///   6. Remove the nil-bytes entry; retry → real blob replicates.
#[test]
fn real_abort_restores_dirty_blobs_alongside_rows() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let destination = make_storage(&schema);

    // Insert a row and full-flush as baseline.
    let row_id = Uuid::new_v4();
    source.row_store()
        .upsert("items", item_row(row_id, 0b0001), &["id".to_string()])
        .expect("upsert baseline");
    let full_cursor = replication::flush(&source, &destination, &schema).expect("flush");
    assert_eq!(full_cursor.rows_written, 1);

    // Start session AFTER baseline.
    let session = IncrementalReplicationSession::start(&source, &schema);

    // Put a real blob — InMemory observer delivers the event.
    let real_key = "real-blob-key";
    let real_bytes: Vec<u8> = vec![0xDE, 0xAD, 0xBE, 0xEF];
    source.blob_store().put(real_key, &real_bytes).expect("put real blob");

    // Drain blob channel: accumulates the real Put event.
    session.drain_blob_channel();
    assert!(session.blob_dirty.count() >= 1,
        "BlobDirtyAccumulator must hold the real Put before inject");

    // Inject a second blob key with nil bytes to trigger the fail-loud path
    // in the transaction closure (BlobEvent::Put with bytes: None).
    let poison_key = "poison-blob-key";
    session.blob_dirty.inject_nil_bytes_put(poison_key.to_string());
    assert!(session.blob_dirty.count() >= 2,
        "BlobDirtyAccumulator must hold both the real Put and the nil-bytes poison entry");

    // Dirty the row so it is also in the dirty-set.
    source.row_store()
        .upsert("items", item_row(row_id, 0b1111), &["id".to_string()])
        .expect("update row");
    session.drain_channels();
    assert_eq!(session.dirty_set.count(), 1,
        "dirty_set must hold the updated row before the failing sync");

    // --- First sync must fail on the nil-bytes Put. ---
    let result = session.sync(&source, &destination, full_cursor.clone());
    assert!(result.is_err(),
        "sync must fail when a blob Put entry has nil bytes (fail-loud contract)");

    // Destination blob must not have been written (transaction rolled back).
    assert!(destination.blob_store().get(real_key).expect("get after abort").is_none(),
        "real blob must not be at destination after the failed sync");

    // RETRY-PRESERVATION: both the real blob and the row dirty key must be restored.
    // No sleep: the restore in the Rust sync error path is synchronous (map_err runs
    // inline, not in a spawned task), so the restore is complete when sync() returns.
    assert!(session.blob_dirty.count() >= 1,
        "BlobDirtyAccumulator must be restored after abort (got {})", session.blob_dirty.count());
    assert!(session.dirty_set.count() >= 1,
        "Row dirty-set must be restored after abort (got {})", session.dirty_set.count());

    // Remove the poison entry by draining and re-accumulating only the real blob.
    // (In production, the caller would fix the underlying issue — here we can't
    // easily re-accumulate via the public API, so we drain and re-accumulate.)
    let drained = session.blob_dirty.drain();
    let real_entries: Vec<_> = drained.into_iter()
        .filter(|(k, _)| k.as_str() != poison_key)
        .collect();
    session.blob_dirty.restore(&real_entries);

    // Drain the row dirty-set too so it survives for the retry.
    // (drain was NOT called by the abort — the restore brought it back; confirm count.)
    assert!(session.dirty_set.count() >= 1,
        "Row dirty-set must still be non-empty for retry");

    // --- Retry sync: real blob must replicate. ---
    let retry_cursor = session.sync(&source, &destination, full_cursor)
        .expect("retry sync must succeed after removing the poison entry").cursor;
    assert!(retry_cursor.blobs_written >= 1,
        "Retry must replicate the real blob that was drain-restored (got {})", retry_cursor.blobs_written);
    assert!(retry_cursor.rows_written >= 1,
        "Retry must replicate the row that was drain-restored (got {})", retry_cursor.rows_written);

    let actual = destination.blob_store().get(real_key).expect("get after retry")
        .expect("real blob must be at destination after retry");
    assert_eq!(actual, real_bytes, "Real blob must be byte-identical at destination after retry");
}

/// Abort-then-retry restores dirty blob keys.
#[test]
fn abort_then_retry_restores_dirty_blob_keys() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let destination = make_storage(&schema);

    let session = IncrementalReplicationSession::start(&source, &schema);

    // Put a blob on source.
    let blob_key = "retry-blob";
    let blob_bytes: Vec<u8> = vec![0xAB, 0xCD, 0xEF];
    source.blob_store().put(blob_key, &blob_bytes).expect("put");

    // Insert a row to make dirty-set non-empty.
    source.row_store()
        .upsert("items", item_row(Uuid::new_v4(), 0b0001), &["id".to_string()])
        .expect("upsert");
    session.drain_channels();
    session.drain_blob_channel();

    assert!(session.blob_dirty.count() >= 1,
        "BlobDirtyAccumulator must contain the put event");

    // Drain the blob accumulator (simulates what sync does before fallible work).
    let drained = session.blob_dirty.drain();
    assert!(!drained.is_empty(), "Drain must return at least 1 entry");

    // Blob must not be in destination yet.
    assert!(destination.blob_store().get(blob_key).expect("get").is_none(),
        "Blob must not be in destination before sync");

    // Restore the drained blobs (simulates the error-path restore).
    session.blob_dirty.restore(&drained);
    assert!(session.blob_dirty.count() >= 1,
        "BlobDirtyAccumulator must still contain the key after restore");

    // Clean sync — blob must propagate.
    let zero_cursor = ReplicationCursor {
        hlc_watermark: None, rows_written: 0, audit_events_written: 0, blobs_written: 0
    };
    let cursor = session.sync(&source, &destination, zero_cursor)
        .expect("retry sync failed").cursor;
    assert!(cursor.blobs_written >= 1, "Retry sync must replicate the blob");

    let actual = destination.blob_store().get(blob_key).expect("get")
        .expect("blob must be present after retry sync");
    assert_eq!(actual, blob_bytes,
        "Blob must be byte-identical at destination after retry sync");
}
