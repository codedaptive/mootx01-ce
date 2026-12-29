// codechi:test rit
//! Incremental replication tests: tombstones and expunges, deletions-only cycles, coarse changes, the held watermark.

use super::support::{item_row, make_sqlite_storage, make_storage, pk_less_schema, synthetic_schema};
use crate::incremental_replication::tests_helpers;
use crate::incremental_replication::IncrementalReplicationSession;
use crate::observer::{StorageEvent, TableChange};
use crate::predicate::StoragePredicate;
use crate::replication::{self, ReplicationCursor};
use crate::storage::Storage;
use crate::types::{Column, TypedValue};
use std::collections::BTreeMap;
use substrate_types::hlc::HLC;
use uuid::Uuid;

/// TOMBSTONE-THEN-REPLICATE, the confidentiality case stated
/// directly rather than inferred from the generic update test.
///
/// A withdrawal marks the row rather than removing it: `tombstoned_at` goes
/// from null to a timestamp through a predicate update. If that update does
/// not travel, the destination keeps
/// presenting a withdrawn row as live — and because a later insert would
/// advance the destination's audit watermark anyway, the system would record
/// that it had replicated a withdrawal it never sent.
///
/// Both shapes are asserted: the withdrawn row carries its tombstone at the
/// destination, and an expunged (hard-deleted) row is absent entirely.
#[test]
fn tombstoned_and_expunged_rows_are_not_live_at_destination_after_one_cycle() {
    let schema = synthetic_schema();
    let source = make_sqlite_storage(&schema);
    let destination = make_sqlite_storage(&schema);

    let withdrawn_id = Uuid::new_v4();
    let expunged_id = Uuid::new_v4();
    let live_id = Uuid::new_v4();
    for id in [withdrawn_id, expunged_id, live_id] {
        source.row_store().insert("items", item_row(id, 0b0101)).expect("insert");
    }
    let full_cursor = replication::flush(&*source, &*destination, &schema).expect("flush");

    let withdrawn_pred =
        StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(withdrawn_id));

    // Baseline: the destination shows the row as live (no tombstone).
    let baseline = destination.row_store()
        .query("items", Some(&withdrawn_pred), &[], None, None)
        .expect("baseline query");
    assert_eq!(baseline.len(), 1);
    assert_eq!(
        baseline[0].values.get("tombstoned_at"),
        Some(&TypedValue::Null),
        "Before the withdrawal the destination copy must be live"
    );

    let session = IncrementalReplicationSession::start(&*source, &schema);

    // Withdrawal: tombstone the row at the source.
    let mut tombstone_values = BTreeMap::new();
    tombstone_values.insert(
        "tombstoned_at".to_string(),
        TypedValue::Timestamp(1_800_000_000),
    );
    source.row_store()
        .update("items", tombstone_values, &withdrawn_pred)
        .expect("tombstone update");
    // Expunge: remove the row at the source outright.
    let expunged_pred =
        StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(expunged_id));
    source.row_store().delete("items", &expunged_pred).expect("expunge delete");

    session.drain_channels();
    let outcome = session.sync(&*source, &*destination, full_cursor).expect("sync");
    assert!(outcome.is_complete(), "Both changes are resolvable by re-scan");

    // The withdrawn row must carry its tombstone at the destination, so a
    // tombstone-honouring read no longer returns it as live.
    let withdrawn_rows = destination.row_store()
        .query("items", Some(&withdrawn_pred), &[], None, None)
        .expect("query withdrawn");
    assert_eq!(withdrawn_rows.len(), 1);
    assert_ne!(
        withdrawn_rows[0].values.get("tombstoned_at"),
        Some(&TypedValue::Null),
        "The destination must not still present a withdrawn row as live"
    );

    // The expunged row must be absent outright.
    assert!(
        destination.row_store().query("items", Some(&expunged_pred), &[], None, None)
            .expect("query expunged").is_empty(),
        "An expunged row must not be readable at the destination"
    );

    // The untouched row is unaffected.
    let live_pred =
        StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(live_id));
    let live_rows = destination.row_store()
        .query("items", Some(&live_pred), &[], None, None)
        .expect("query live");
    assert_eq!(live_rows.len(), 1, "An untouched row must survive the reconciliation");
    assert_eq!(live_rows[0].values.get("tombstoned_at"), Some(&TypedValue::Null));
}

/// A cycle whose only activity was deletions does not report as a
/// no-op.
///
/// A deletions-only cycle must not return `from_cursor` verbatim, which would be
/// indistinguishable from an idle cycle. The cycle must show its work.
#[test]
fn deletions_only_cycle_is_not_reported_as_a_no_op() {
    let schema = synthetic_schema();
    let source = make_sqlite_storage(&schema);
    let destination = make_sqlite_storage(&schema);

    for _ in 0..3 {
        source.row_store()
            .insert("items", item_row(Uuid::new_v4(), 0b0101))
            .expect("insert");
    }
    let full_cursor = replication::flush(&*source, &*destination, &schema).expect("flush");

    let session = IncrementalReplicationSession::start(&*source, &schema);

    // Deletions and nothing else.
    let deleted = source.row_store()
        .delete("items", &StoragePredicate::IsTrue)
        .expect("delete all");
    assert_eq!(deleted, 3);

    session.drain_channels();
    let outcome = session.sync(&*source, &*destination, full_cursor).expect("sync");

    assert!(
        !outcome.rescanned_tables.is_empty(),
        "A deletions-only cycle must report the work it did, not look idle"
    );
    assert_eq!(
        outcome.cursor.rows_written, 3,
        "All three deletions must be counted, got {}",
        outcome.cursor.rows_written
    );
    assert_eq!(
        destination.row_store().count("items", None).expect("count"), 0,
        "Destination must be emptied"
    );
}

/// A coarse change with neither values nor row_key still resolves by rescan.
/// The synthetic input is one coarse change with no values and no row_key,
/// injected straight into the session.
#[test]
fn postgres_shaped_change_without_values_or_row_key_resolves() {
    let schema = synthetic_schema();
    let source = make_storage(&schema);
    let destination = make_storage(&schema);

    let row_id = Uuid::new_v4();
    source.row_store()
        .upsert("items", item_row(row_id, 0b0001), &["id".to_string()])
        .expect("upsert");
    let full_cursor = replication::flush(&source, &destination, &schema).expect("flush");

    let session = IncrementalReplicationSession::start(&source, &schema);

    // Mutate the source. Its InMemory observer event still reaches the session
    // and sync drains it, so the row path runs alongside the synthetic coarse
    // change; the rescanned_tables assertion below shows the coarse path ran.
    let predicate =
        StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(row_id));
    let mut set_values = BTreeMap::new();
    set_values.insert("adjective_bitmap".to_string(), TypedValue::Bitmap(0b1010));
    source.row_store()
        .update("items", set_values, &predicate)
        .expect("update");

    session.dirty_set.accumulate(&TableChange {
        table: "items".into(),
        event: StorageEvent::Update,
        row_key: None,
        values: None,
        hlc: None,
        origin: crate::observer::ChangeOrigin::Local,
        changed_columns: None,
    });

    let outcome = session.sync(&source, &destination, full_cursor).expect("sync");
    assert_eq!(outcome.rescanned_tables, vec!["items".to_string()]);

    let rows = destination.row_store()
        .query("items", Some(&predicate), &[], None, None)
        .expect("query");
    assert_eq!(
        rows[0].values.get("adjective_bitmap"),
        Some(&TypedValue::Bitmap(0b1010)),
        "A change with neither values nor row_key must still carry the update across"
    );
}

/// The audit watermark does not advance past an unresolved cycle.
///
/// A table with no declared primary key can be neither named nor
/// reconciled. The cycle must refuse it out loud: report it, copy no audit
/// events, and leave the watermark where it was so the next cycle re-reads
/// the same range. Advancing it is what would make the miss permanent.
#[test]
fn watermark_does_not_advance_past_an_unresolved_cycle() {
    let schema = pk_less_schema();
    let source = make_storage(&schema);
    let destination = make_storage(&schema);
    let estate_id = source.configuration().estate_id;

    // An audit event that a resolved cycle WOULD carry the watermark to.
    source.audit_log()
        .append(tests_helpers::make_audit_event(estate_id, Uuid::new_v4(), 9_000))
        .expect("append audit event");

    let session = IncrementalReplicationSession::start(&source, &schema);

    let incoming = HLC::new(1_000, 0, 1);
    let from_cursor = ReplicationCursor {
        hlc_watermark: Some(incoming),
        rows_written: 0,
        audit_events_written: 0,
        blobs_written: 0,
    };

    // A value-less change on the primary-key-less table: unresolvable at
    // both granularities.
    session.dirty_set.accumulate(&TableChange {
        table: "keyless".into(),
        event: StorageEvent::Update,
        row_key: None,
        values: None,
        hlc: None,
        origin: crate::observer::ChangeOrigin::Local,
        changed_columns: None,
    });
    assert_eq!(
        session.dirty_set.pending_unresolvable_tables(),
        vec!["keyless".to_string()],
        "A change on a PK-less table must be recorded as unresolvable, not dropped"
    );

    let outcome = session.sync(&source, &destination, from_cursor).expect("sync");

    assert!(!outcome.is_complete(), "The cycle must report itself incomplete");
    assert_eq!(
        outcome.unresolved_tables,
        vec!["keyless".to_string()],
        "The refusal must name the table"
    );
    assert_eq!(
        outcome.cursor.hlc_watermark,
        Some(incoming),
        "The watermark must be unmoved, got {:?}",
        outcome.cursor.hlc_watermark
    );
    assert_eq!(
        outcome.cursor.audit_events_written, 0,
        "An incomplete cycle must copy no audit events — they move with the watermark"
    );
    assert!(
        destination.audit_log().iterate(None, None, usize::MAX).expect("iterate").is_empty(),
        "No audit event may reach the destination on an incomplete cycle"
    );
}
