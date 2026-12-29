// codechi:test rit
//! Incremental replication tests: cross-backend re-scan, unresolvable changes, and updates that carry their row.

use super::support::{item_row, make_sqlite_storage, make_storage, pk_less_schema, synthetic_schema};
use crate::incremental_replication::{DirtyKey, IncrementalReplicationSession};
use crate::observer::{StorageEvent, TableChange};
use crate::predicate::StoragePredicate;
use crate::replication::{self, ReplicationCursor};
use crate::storage::Storage;
use crate::types::{Column, TypedValue};
use std::collections::BTreeMap;
use substrate_types::hlc::HLC;
use uuid::Uuid;

/// The re-scan reconciliation is safe across DIFFERENT backend
/// types: a durable SQLite source replicating into an InMemory destination.
///
/// Every other incremental replication test that replicates between two
/// storages pairs SQLite with SQLite or InMemory with InMemory, so
/// both ends decode through the same reader and their primary-key encodings
/// necessarily agree. A cross-backend pair does not have that guarantee: the
/// source is read through `source.row_store()` and the destination through
/// `txn.row_store()`, and a value can round-trip into a different
/// `TypedValue` variant between the two.
///
/// The two decoders DO agree for this pair and these column types — this test
/// passes with the reconcile pass on either side of the upserts, which was
/// checked explicitly. So it is not a guard on the pass ordering.
///
/// What it is: the only test that reaches the re-scan reconciliation's
/// SUCCESS path across a cross-backend pair and asserts that a row absent
/// from the source is deleted at the destination.
#[test]
fn rescan_reconciliation_is_safe_across_different_backend_types() {
    let schema = synthetic_schema();
    let source = make_sqlite_storage(&schema);
    let destination = make_storage(&schema); // InMemory — a DIFFERENT backend type

    let kept_id = Uuid::new_v4();
    let doomed_id = Uuid::new_v4();
    source.row_store().insert("items", item_row(kept_id, 0b0001)).expect("insert kept");
    source.row_store().insert("items", item_row(doomed_id, 0b0101)).expect("insert doomed");
    let full_cursor = replication::flush(&*source, &destination, &schema).expect("flush");
    assert_eq!(destination.row_store().count("items", None).expect("count"), 2);

    let session = IncrementalReplicationSession::start(&*source, &schema);

    // One update, which carries its row, and one value-less delete, both on
    // the durable source — the delete has the table re-scanned and reconciled
    // against a destination of a different backend type.
    let kept_pred =
        StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(kept_id));
    let mut set_values = BTreeMap::new();
    set_values.insert("adjective_bitmap".to_string(), TypedValue::Bitmap(0b1111));
    source.row_store().update("items", set_values, &kept_pred).expect("update");
    let doomed_pred =
        StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(doomed_id));
    source.row_store().delete("items", &doomed_pred).expect("delete");

    session.drain_channels();
    let outcome = session.sync(&*source, &destination, full_cursor).expect("sync");
    assert!(outcome.is_complete());

    // The destination must end up matching the source EXACTLY: the surviving
    // row present and updated, the deleted row gone, and — the property that
    // catches a reordering — the table not emptied.
    let all = destination.row_store()
        .query("items", None, &[], None, None)
        .expect("query all");
    assert_eq!(
        all.len(), 1,
        "Destination must hold exactly the surviving row, got {}",
        all.len()
    );
    assert_eq!(all[0].values.get("id"), Some(&TypedValue::Uuid(kept_id)));
    assert_eq!(
        all[0].values.get("adjective_bitmap"),
        Some(&TypedValue::Bitmap(0b1111)),
        "The surviving row must carry the updated value"
    );
}

/// An unresolvable change withholds the watermark without vetoing
/// the rest of the cycle: resolvable row work still propagates.
#[test]
fn unresolvable_change_still_lets_resolvable_work_through() {
    let schema = pk_less_schema();
    let source = make_storage(&schema);
    let destination = make_storage(&schema);

    let session = IncrementalReplicationSession::start(&source, &schema);

    // One resolvable insert on the keyed table…
    source.row_store()
        .upsert("items", item_row(Uuid::new_v4(), 0b0101), &["id".to_string()])
        .expect("upsert");
    session.drain_channels();
    assert_eq!(session.dirty_set.count(), 1);
    // …alongside one unresolvable change on the keyless table.
    session.dirty_set.accumulate(&TableChange {
        table: "keyless".into(),
        event: StorageEvent::Delete,
        row_key: None,
        values: None,
        hlc: None,
        origin: crate::observer::ChangeOrigin::Local,
        changed_columns: None,
    });

    let incoming = HLC::new(1_000, 0, 1);
    let outcome = session
        .sync(
            &source,
            &destination,
            ReplicationCursor {
                hlc_watermark: Some(incoming),
                rows_written: 0,
                audit_events_written: 0,
                blobs_written: 0,
            },
        )
        .expect("sync");

    assert!(!outcome.is_complete());
    assert_eq!(outcome.cursor.hlc_watermark, Some(incoming), "Watermark withheld");
    assert_eq!(
        destination.row_store().count("items", None).expect("count"), 1,
        "Resolvable row work must still reach the destination"
    );
}

// ── Updates that carry their row (S-245, C3) ────────────────────────

/// A SQLite update that keeps the primary key carries its post-update row, so
/// it dirties exactly that row and no table.
#[test]
fn sqlite_update_keeping_primary_key_marks_row_dirt() {
    let schema = synthetic_schema();
    let source = make_sqlite_storage(&schema);
    let row_id = Uuid::new_v4();
    source.row_store().insert("items", item_row(row_id, 0b0001)).expect("insert");
    let session = IncrementalReplicationSession::start(&*source, &schema);

    let mut set_values = BTreeMap::new();
    set_values.insert("adjective_bitmap".to_string(), TypedValue::Bitmap(0b1111));
    let predicate =
        StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(row_id));
    source.row_store().update("items", set_values, &predicate).expect("update");

    session.drain_channels();
    assert!(
        session.dirty_set.pending_rescan_tables().is_empty(),
        "An update keeping its primary key must not mark the table for re-scan"
    );
    assert_eq!(
        session.dirty_set.drain().keys,
        vec![DirtyKey::new(
            "items".to_string(),
            BTreeMap::from([("id".to_string(), TypedValue::Uuid(row_id))]),
        )],
        "The update dirties exactly the row it updated"
    );
}

/// An update on SQLite whose SET names the primary key under `set_name` moves
/// the row from `before` to `after`. The table is marked for re-scan, so the
/// destination drops the row under the old key and holds it under the new one.
fn check_sqlite_primary_key_rewrite_marks_table_for_rescan(set_name: &str) {
    let schema = synthetic_schema();
    let source = make_sqlite_storage(&schema);
    let destination = make_sqlite_storage(&schema);
    let before = Uuid::new_v4();
    let after = Uuid::new_v4();
    source.row_store().insert("items", item_row(before, 0b0001)).expect("insert");
    let full_cursor = replication::flush(&*source, &*destination, &schema).expect("flush");
    let session = IncrementalReplicationSession::start(&*source, &schema);

    let mut set_values = BTreeMap::new();
    set_values.insert(set_name.to_string(), TypedValue::Uuid(after));
    let by_before =
        StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(before));
    let updated = source.row_store().update("items", set_values, &by_before).expect("update");
    assert_eq!(updated, 1, "The rewrite matches the one row");

    session.drain_channels();
    assert_eq!(
        session.dirty_set.pending_rescan_tables(),
        vec!["items".to_string()],
        "A primary-key rewrite through SET {set_name:?} must mark its table for re-scan"
    );
    assert_eq!(
        session.dirty_set.count(), 0,
        "A primary-key rewrite must not be recorded as row dirt under the new key only"
    );

    let outcome = session.sync(&*source, &*destination, full_cursor).expect("sync");
    assert!(outcome.is_complete());
    let by_after =
        StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(after));
    assert!(
        destination.row_store().query("items", Some(&by_before), &[], None, None)
            .expect("query old key").is_empty(),
        "The destination must not keep the row under its old key"
    );
    assert_eq!(
        destination.row_store().query("items", Some(&by_after), &[], None, None)
            .expect("query new key").len(),
        1,
        "The destination must hold the row under its new key"
    );
}

#[test]
fn sqlite_update_rewriting_primary_key_marks_table_for_rescan() {
    check_sqlite_primary_key_rewrite_marks_table_for_rescan("id");
}

/// SQLite resolves `SET "ID"` to the key column `id`; the comparison with the
/// primary-key columns is ASCII case-insensitive.
#[test]
fn sqlite_differently_cased_primary_key_rewrite_marks_table_for_rescan() {
    check_sqlite_primary_key_rewrite_marks_table_for_rescan("ID");
}

/// An update whose changed columns are unknown may have rewritten the key, so
/// even with a full row in `values` the table is marked for re-scan.
#[test]
fn update_change_without_changed_columns_marks_table_for_rescan() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let session = IncrementalReplicationSession::start(&source, &schema);
    let row_id = Uuid::new_v4();

    session.dirty_set.accumulate(&TableChange {
        table: "items".into(),
        event: StorageEvent::Update,
        row_key: Some(row_id),
        values: Some(item_row(row_id, 0b0011)),
        hlc: None,
        origin: crate::observer::ChangeOrigin::Local,
        changed_columns: None,
    });

    assert_eq!(
        session.dirty_set.pending_rescan_tables(),
        vec!["items".to_string()],
        "An update without changed_columns must mark its table for re-scan"
    );
    assert_eq!(
        session.dirty_set.count(), 0,
        "An update without changed_columns must not be recorded as row dirt"
    );
}
