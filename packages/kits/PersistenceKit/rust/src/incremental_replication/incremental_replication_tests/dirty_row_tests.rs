// codechi:test rit
//! Incremental replication tests: dirty-row selection, deletes, restart, empty cycles, multiple tables, audit delta.

use super::support::{event_row, item_row, make_storage, synthetic_schema};
use crate::incremental_replication::tests_helpers;
use crate::incremental_replication::IncrementalReplicationSession;
use crate::predicate::StoragePredicate;
use crate::replication::{self, ReplicationCursor};
use crate::storage::Storage;
use crate::types::{Column, TypedValue};
use substrate_types::hlc::HLC;
use uuid::Uuid;

// ── Only dirty rows replicated ─────────────────────────────────

/// Write 100 rows to source (no session), full-flush baseline to
/// destination, start session, update 3 rows → only 3 replicated.
#[test]
fn only_dirty_rows_replicated() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let destination = make_storage(&schema);

    // Insert 100 rows — session not started yet, so these won't dirty.
    let mut all_ids: Vec<Uuid> = Vec::new();
    for _ in 0..100 {
        let id = Uuid::new_v4();
        all_ids.push(id);
        source.row_store()
            .upsert("items", item_row(id, 0b0101), &["id".to_string()])
            .expect("upsert failed");
    }

    // Full-flush baseline.
    let full_cursor = replication::flush(&source, &destination, &schema).expect("flush failed");
    assert_eq!(full_cursor.rows_written, 100, "Baseline should copy 100 rows");

    // Start session AFTER baseline.
    let session = IncrementalReplicationSession::start(&source, &schema);

    // Update exactly 3 rows — these 3 become dirty.
    let dirty_ids: Vec<Uuid> = all_ids[..3].to_vec();
    for &id in &dirty_ids {
        source.row_store()
            .upsert("items", item_row(id, 0b1111), &["id".to_string()])
            .expect("upsert dirty failed");
    }

    // Drain channels: pull the 3 update events from the observer.
    session.drain_channels();
    assert_eq!(session.dirty_set.count(), 3, "Should have exactly 3 dirty rows");

    // Incremental sync.
    let inc_cursor = session.sync(&source, &destination, full_cursor.clone())
        .expect("incremental sync failed").cursor;
    assert_eq!(inc_cursor.rows_written, 3, "Incremental sync should write only 3 dirty rows");

    // Destination must still have 100 rows.
    let dst_count = destination.row_store().count("items", None).expect("count failed");
    assert_eq!(dst_count, 100, "Destination must still have 100 rows");

    // The 3 dirty rows must have updated bitmap value.
    for &id in &dirty_ids {
        let predicate = StoragePredicate::Eq(
            Column::new("items", "id"),
            TypedValue::Uuid(id),
        );
        let rows = destination.row_store()
            .query("items", Some(&predicate), &[], None, None)
            .expect("query failed");
        assert_eq!(rows.len(), 1);
        assert_eq!(
            rows[0].values.get("adjective_bitmap"),
            Some(&TypedValue::Bitmap(0b1111)),
            "Dirty row should have updated bitmap"
        );
    }
}

// ── Delete propagation ──────────────────────────────────────────

/// Delete a row on source → destination deletes it on next sync.
#[test]
fn delete_propagation() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let destination = make_storage(&schema);

    // Insert one row, full-flush baseline.
    let row_id = Uuid::new_v4();
    source.row_store()
        .upsert("items", item_row(row_id, 0b0101), &["id".to_string()])
        .expect("upsert failed");
    let full_cursor = replication::flush(&source, &destination, &schema).expect("flush");
    assert_eq!(full_cursor.rows_written, 1);

    // Start session.
    let session = IncrementalReplicationSession::start(&source, &schema);

    // Delete the row from source.
    let del_pred = StoragePredicate::Eq(
        Column::new("items", "id"),
        TypedValue::Uuid(row_id),
    );
    source.row_store().delete("items", &del_pred).expect("delete failed");

    // Drain channels.
    session.drain_channels();
    assert_eq!(session.dirty_set.count(), 1, "Delete should dirty 1 key");

    // Sync — re-scan finds no row → delete issued to destination.
    let del_cursor = session.sync(&source, &destination, full_cursor)
        .expect("sync failed").cursor;
    assert_eq!(del_cursor.rows_written, 1, "Delete sync should record 1 operation");

    let dst_count = destination.row_store().count("items", None).expect("count");
    assert_eq!(dst_count, 0, "Destination must not have the deleted row");
}

// ── Restart-resume from watermark ──────────────────────────────

/// New session with saved cursor; only new audit events after watermark.
#[test]
fn restart_resume_from_watermark() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let destination = make_storage(&schema);
    let estate_id = source.configuration().estate_id;

    // Insert row 1 + audit event 1, full-flush baseline.
    let id1 = Uuid::new_v4();
    source.row_store()
        .upsert("items", item_row(id1, 0b0001), &["id".to_string()])
        .expect("upsert r1");
    let ae1 = tests_helpers::make_audit_event(estate_id, id1, 1_000);
    source.audit_log().append(ae1.clone()).expect("append ae1");

    let full_cursor = replication::flush(&source, &destination, &schema).expect("flush");
    let watermark = full_cursor.hlc_watermark;
    assert!(watermark.is_some(), "Watermark should be non-nil");

    // Start new session (simulates restart with saved cursor).
    let session2 = IncrementalReplicationSession::start(&source, &schema);

    // Insert row 2 + audit event 2 with HLC strictly after the watermark.
    let id2 = Uuid::new_v4();
    source.row_store()
        .upsert("items", item_row(id2, 0b1010), &["id".to_string()])
        .expect("upsert r2");
    let ae2 = tests_helpers::make_audit_event(estate_id, id2, 2_000);
    source.audit_log().append(ae2).expect("append ae2");

    // Drain channels.
    session2.drain_channels();

    let cursor2 = session2.sync(&source, &destination, full_cursor)
        .expect("sync2 failed").cursor;

    assert_eq!(cursor2.rows_written, 1, "Second session should sync only the new row");
    assert_eq!(cursor2.audit_events_written, 1,
        "Second session should sync only the new audit event (after watermark)");

    let dst_count = destination.row_store().count("items", None).expect("count");
    assert_eq!(dst_count, 2, "Destination must have both rows");
}

// ── Empty dirty-set returns cursor unchanged ────────────────────

/// Empty dirty-set sync returns the fromCursor unchanged.
#[test]
fn empty_dirty_set_returns_cursor_unchanged() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let destination = make_storage(&schema);

    let session = IncrementalReplicationSession::start(&source, &schema);

    let hlc = HLC::new(42_000, 7, 3);
    let input_cursor = ReplicationCursor {
        hlc_watermark: Some(hlc),
        rows_written: 17,
        audit_events_written: 5,
        blobs_written: 0,
    };

    // No writes → empty dirty-set (after drain_channels).
    let output_cursor = session.sync(&source, &destination, input_cursor.clone())
        .expect("sync failed").cursor;

    assert_eq!(output_cursor.hlc_watermark, Some(hlc));
    assert_eq!(output_cursor.rows_written, 17);
    assert_eq!(output_cursor.audit_events_written, 5);
}

// ── Session observes multiple tables ────────────────────────────

/// Session subscribes to all tables; dirty keys from each accumulate.
#[test]
fn session_observes_multiple_tables() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let destination = make_storage(&schema);

    let session = IncrementalReplicationSession::start(&source, &schema);

    // Insert one item + one event.
    let item_id = Uuid::new_v4();
    source.row_store()
        .upsert("items", item_row(item_id, 0b0110), &["id".to_string()])
        .expect("upsert item");

    let topic_id = Uuid::new_v4();
    let hlc = HLC::new(5_000, 0, 1);
    source.row_store()
        .upsert("events", event_row(topic_id, 1, hlc), &["topic_id".to_string(), "seq".to_string()])
        .expect("upsert event");

    session.drain_channels();
    assert_eq!(session.dirty_set.count(), 2,
        "Session should have 2 dirty keys: 1 item + 1 event");

    let zero_cursor = ReplicationCursor { hlc_watermark: None, rows_written: 0, audit_events_written: 0, blobs_written: 0 };
    let cursor = session.sync(&source, &destination, zero_cursor)
        .expect("sync failed").cursor;
    assert_eq!(cursor.rows_written, 2);

    let item_count = destination.row_store().count("items", None).expect("count items");
    let event_count = destination.row_store().count("events", None).expect("count events");
    assert_eq!(item_count, 1);
    assert_eq!(event_count, 1);
}

// ── Audit event delta ────────────────────────────────────────────

/// Only audit events after the watermark are sent on incremental sync.
#[test]
fn audit_event_delta_only_new_events_after_watermark() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let destination = make_storage(&schema);
    let estate_id = source.configuration().estate_id;

    // Append 2 audit events + 1 row; full-flush as baseline.
    let ae1 = tests_helpers::make_audit_event(estate_id, Uuid::new_v4(), 1_000);
    let ae2 = tests_helpers::make_audit_event(estate_id, Uuid::new_v4(), 2_000);
    source.audit_log().append_batch(vec![ae1, ae2]).expect("append batch");

    let id1 = Uuid::new_v4();
    source.row_store()
        .upsert("items", item_row(id1, 0b0001), &["id".to_string()])
        .expect("upsert");

    let full_cursor = replication::flush(&source, &destination, &schema).expect("flush");
    let dst_audit_after_full = destination.audit_log().count().expect("count");
    assert_eq!(dst_audit_after_full, 2, "Baseline flush should deliver both audit events");

    // Start session AFTER baseline.
    let session = IncrementalReplicationSession::start(&source, &schema);

    // Append event 3 with HLC strictly after watermark.
    let ae3 = tests_helpers::make_audit_event(estate_id, Uuid::new_v4(), 3_000);
    source.audit_log().append(ae3).expect("append ae3");

    // Insert another row so dirty-set is non-empty.
    let id2 = Uuid::new_v4();
    source.row_store()
        .upsert("items", item_row(id2, 0b1000), &["id".to_string()])
        .expect("upsert2");

    session.drain_channels();

    let cursor2 = session.sync(&source, &destination, full_cursor)
        .expect("sync2 failed").cursor;
    assert_eq!(cursor2.audit_events_written, 1,
        "Incremental sync should deliver only the new audit event");

    let dst_audit_total = destination.audit_log().count().expect("count total");
    assert_eq!(dst_audit_total, 3, "Destination must have all 3 audit events");
}
