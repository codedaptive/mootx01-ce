// codechi:test zit
//! Incremental replication tests: the full snapshot beside a session, and abort-then-retry of dirty keys.

use super::support::{item_row, make_storage, synthetic_schema};
use crate::incremental_replication::IncrementalReplicationSession;
use crate::predicate::StoragePredicate;
use crate::replication;
use crate::storage::Storage;
use crate::types::{Column, TypedValue};
use uuid::Uuid;

// ── Full-snapshot path unchanged ────────────────────────────────

/// Full-snapshot flush still works alongside an active session.
#[test]
fn full_snapshot_path_unchanged_beside_session() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let destination = make_storage(&schema);

    let session = IncrementalReplicationSession::start(&source, &schema);

    // Insert 5 rows.
    for _ in 0..5 {
        source.row_store()
            .upsert("items", item_row(Uuid::new_v4(), 0b0001), &["id".to_string()])
            .expect("upsert");
    }

    // Full flush.
    let full_cursor = replication::flush(&source, &destination, &schema).expect("flush");
    assert_eq!(full_cursor.rows_written, 5);

    let dst_count = destination.row_store().count("items", None).expect("count");
    assert_eq!(dst_count, 5);

    // Second full flush — idempotent.
    let full_cursor2 = replication::flush(&source, &destination, &schema).expect("flush2");
    assert_eq!(full_cursor2.rows_written, 5);
    let dst_count2 = destination.row_store().count("items", None).expect("count2");
    assert_eq!(dst_count2, 5, "Second full flush must not duplicate rows");

    let _ = session; // session still usable
}

// ── Abort-then-retry restores dirty keys ────────────────────────

/// Abort-then-retry: drain the dirty-set (simulating what sync does
/// before any fallible work), call restore (simulating the error-path restore),
/// verify the keys survive, then do a clean sync that replicates them.
///
/// This is the abort-then-retry gate-return criterion:
///   1. Dirty rowA.
///   2. Drain the dirty-set into a local (simulates sync draining before work).
///   3. Call restore with the drained keys (simulates the error path).
///   4. Dirty-set must still contain rowA.
///   5. Clean sync → rowA replicates successfully.
#[test]
fn abort_then_retry_restores_dirty_keys() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let destination = make_storage(&schema);

    // Insert one row and full-flush as baseline.
    let row_id = Uuid::new_v4();
    source.row_store()
        .upsert("items", item_row(row_id, 0b0001), &["id".to_string()])
        .expect("upsert failed");
    let full_cursor = replication::flush(&source, &destination, &schema).expect("flush failed");
    assert_eq!(full_cursor.rows_written, 1, "Baseline should copy 1 row");

    // Start session AFTER baseline.
    let session = IncrementalReplicationSession::start(&source, &schema);

    // Update the row to make it dirty.
    source.row_store()
        .upsert("items", item_row(row_id, 0b1111), &["id".to_string()])
        .expect("upsert dirty failed");
    session.drain_channels();
    assert_eq!(session.dirty_set.count(), 1, "Should have exactly 1 dirty row");

    // Simulate a failed sync: drain the keys, then restore them (as the error
    // path does). This verifies the restore mechanism without requiring a
    // concrete FailingStorage implementation.
    let drained = session.dirty_set.drain();
    assert_eq!(drained.keys.len(), 1, "Drain should return 1 key");
    assert_eq!(session.dirty_set.count(), 0, "After drain, dirty-set must be empty");

    // Restore — simulates what sync does when it encounters an error.
    session.dirty_set.restore(&drained);
    assert_eq!(session.dirty_set.count(), 1,
        "After restore, dirty-set must contain the drained key again");

    // Now do a real sync — it should replicate the restored dirty key.
    let cursor = session.sync(&source, &destination, full_cursor)
        .expect("retry sync failed").cursor;
    assert_eq!(cursor.rows_written, 1, "Retry sync must replicate the restored dirty row");

    // Verify the updated bitmap value arrived at destination.
    let predicate = StoragePredicate::Eq(
        Column::new("items", "id"),
        TypedValue::Uuid(row_id),
    );
    let rows = destination.row_store()
        .query("items", Some(&predicate), &[], None, None)
        .expect("query failed");
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].values.get("adjective_bitmap"),
        Some(&TypedValue::Bitmap(0b1111)),
        "Retry sync must have written the updated row"
    );
}

// ── Keys dirtied during failed run survive alongside restored keys ──

/// Keys dirtied DURING a failed sync run survive in the dirty-set
/// alongside the restored drained keys (union, no overwrite of newer dirt).
///
/// Setup:
///   1. Dirty rowA (will be drained).
///   2. Drain rowA into a local, then accumulate rowB (simulates new observer
///      event arriving DURING the failed run, after the drain).
///   3. Restore rowA — dirty-set now has both rowA and rowB.
///   4. Sync → both rowA and rowB replicate.
#[test]
fn keys_dirtied_during_failed_run_survive_alongside_restored_keys() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let destination = make_storage(&schema);

    let row_a_id = Uuid::new_v4();
    let row_b_id = Uuid::new_v4();

    source.row_store()
        .upsert("items", item_row(row_a_id, 0b0001), &["id".to_string()])
        .expect("upsert rowA");
    source.row_store()
        .upsert("items", item_row(row_b_id, 0b0010), &["id".to_string()])
        .expect("upsert rowB");

    let full_cursor = replication::flush(&source, &destination, &schema).expect("flush failed");
    assert_eq!(full_cursor.rows_written, 2, "Baseline should copy 2 rows");

    let session = IncrementalReplicationSession::start(&source, &schema);

    // Update rowA — it gets dirtied.
    source.row_store()
        .upsert("items", item_row(row_a_id, 0b1001), &["id".to_string()])
        .expect("update rowA");
    session.drain_channels();
    assert_eq!(session.dirty_set.count(), 1, "Only rowA dirtied so far");

    // Drain (simulates sync draining before fallible work).
    let drained = session.dirty_set.drain();
    assert_eq!(drained.keys.len(), 1, "Drain must yield 1 key (rowA)");

    // Accumulate rowB AFTER drain (simulates observer event during inflight sync).
    source.row_store()
        .upsert("items", item_row(row_b_id, 0b1010), &["id".to_string()])
        .expect("update rowB");
    session.drain_channels();
    assert_eq!(session.dirty_set.count(), 1, "rowB accumulated after drain");

    // Restore rowA — dirty-set must now have both rowA and rowB (union).
    session.dirty_set.restore(&drained);
    assert_eq!(session.dirty_set.count(), 2,
        "After restore, dirty-set must contain both rowA (restored) and rowB (new)");

    // Sync must replicate both rows.
    let cursor = session.sync(&source, &destination, full_cursor)
        .expect("sync failed").cursor;
    assert_eq!(cursor.rows_written, 2,
        "Sync must replicate both rowA (restored) and rowB (new dirty)");

    // Verify updated values at destination.
    let pred_a = StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(row_a_id));
    let rows_a = destination.row_store()
        .query("items", Some(&pred_a), &[], None, None).expect("query rowA");
    assert_eq!(rows_a[0].values.get("adjective_bitmap"), Some(&TypedValue::Bitmap(0b1001)));

    let pred_b = StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(row_b_id));
    let rows_b = destination.row_store()
        .query("items", Some(&pred_b), &[], None, None).expect("query rowB");
    assert_eq!(rows_b[0].values.get("adjective_bitmap"), Some(&TypedValue::Bitmap(0b1010)));
}
