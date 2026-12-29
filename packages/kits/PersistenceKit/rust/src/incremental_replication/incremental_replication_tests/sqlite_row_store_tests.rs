// codechi:test zit
//! Incremental replication tests: updates and deletes through the SQLite row store.

use super::support::{item_row, make_sqlite_storage, synthetic_schema};
use crate::incremental_replication::IncrementalReplicationSession;
use crate::predicate::StoragePredicate;
use crate::replication;
use crate::storage::Storage;
use crate::types::{Column, TypedValue};
use std::collections::BTreeMap;
use uuid::Uuid;

// ── Value-less changes on a durable backend ────────────
//
// These tests exercise replication from SQLite. Value-less deletes and
// updates whose payload is withheld require table reconciliation when the
// change cannot name the affected row.

/// An update through `row_store.update` on SQLite reaches the
/// destination. The update carries its post-update row and keeps the primary
/// key, so it is attributed to that row: the row is upserted without a
/// table re-scan.
#[test]
fn update_through_row_store_propagates_on_sqlite() {
    let schema = synthetic_schema();
    let source = make_sqlite_storage(&schema);
    let destination = make_sqlite_storage(&schema);

    let row_id = Uuid::new_v4();
    source.row_store()
        .insert("items", item_row(row_id, 0b0001))
        .expect("insert");
    let full_cursor = replication::flush(&*source, &*destination, &schema).expect("flush");
    assert_eq!(full_cursor.rows_written, 1);

    let session = IncrementalReplicationSession::start(&*source, &schema);

    // Predicate update that leaves the primary key alone.
    let mut set_values = BTreeMap::new();
    set_values.insert("adjective_bitmap".to_string(), TypedValue::Bitmap(0b1111));
    let predicate =
        StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(row_id));
    let updated = source.row_store()
        .update("items", set_values, &predicate)
        .expect("update");
    assert_eq!(updated, 1, "Source update must affect exactly one row");

    session.drain_channels();
    assert!(
        session.dirty_set.pending_rescan_tables().is_empty(),
        "An update carrying its row and keeping its key must not mark the table for re-scan"
    );
    assert_eq!(
        session.dirty_set.count(), 1,
        "The updated row is named from the row the change carries"
    );

    let outcome = session.sync(&*source, &*destination, full_cursor).expect("sync");
    assert!(outcome.rescanned_tables.is_empty(), "Row dirt needs no re-scan");
    assert!(outcome.is_complete(), "Nothing here is unresolvable");

    let rows = destination.row_store()
        .query("items", Some(&predicate), &[], None, None)
        .expect("query");
    assert_eq!(rows.len(), 1, "Destination must still hold the row");
    assert_eq!(
        rows[0].values.get("adjective_bitmap"),
        Some(&TypedValue::Bitmap(0b1111)),
        "Destination must carry the UPDATED value, not the pre-update one"
    );
}

/// K-258 / B-11. Swift twin: `sessionNeverAccumulatesChangeCommittedBeforeStartOnSQLite`.
/// The insert precedes the snapshot flush and subscription; only the later
/// update may dirty the session. The update rewrites the primary key, so it
/// lands as table dirt and names no row of its own.
// slow: 256 fresh-estate subscription-boundary rounds retain margin beyond the observed missed-delivery rounds.
#[test]
fn session_never_accumulates_change_committed_before_start_on_sqlite() {
    check_pre_start_change_on_sqlite(true);
}

/// Swift twin: `sessionNeverAccumulatesChangeCommittedBeforeStartWithoutFlushOnSQLite`.
/// Omitting the flush must not let a pre-subscription insert enter the session.
// slow: 256 fresh-estate subscription-boundary rounds retain margin beyond the observed missed-delivery rounds.
#[test]
fn session_never_accumulates_change_committed_before_start_without_flush_on_sqlite() {
    check_pre_start_change_on_sqlite(false);
}

fn check_pre_start_change_on_sqlite(flush_before_start: bool) {
    const ROUNDS: usize = 256;
    let schema = synthetic_schema();
    for round in 1..=ROUNDS {
        let source = make_sqlite_storage(&schema);
        let destination = make_sqlite_storage(&schema);
        let row_id = Uuid::new_v4();
        source.row_store()
            .insert("items", item_row(row_id, 0b0001))
            .expect("insert");
        if flush_before_start {
            let cursor = replication::flush(&*source, &*destination, &schema).expect("flush");
            assert_eq!(cursor.rows_written, 1, "round {round} of {ROUNDS}");
        }
        let session = IncrementalReplicationSession::start(&*source, &schema);
        // A key rewrite is table dirt, so any dirty key is the pre-start insert's.
        let mut set_values = BTreeMap::new();
        set_values.insert("id".to_string(), TypedValue::Uuid(Uuid::new_v4()));
        let predicate =
            StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(row_id));
        let updated = source.row_store()
            .update("items", set_values, &predicate)
            .expect("update");
        assert_eq!(updated, 1, "round {round} of {ROUNDS}");
        session.drain_channels();
        assert_eq!(
            session.dirty_set.pending_rescan_tables(),
            vec!["items".to_string()],
            "round {round} of {ROUNDS}: the post-start key-rewriting update must arrive"
        );
        assert_eq!(
            session.dirty_set.count(), 0,
            "round {round} of {ROUNDS}, flush_before_start={flush_before_start}: dirty keys {:?}; pre-start insert row {row_id}",
            session.dirty_set.drain().keys
        );
    }
}

/// A delete through `row_store.delete` on SQLite removes the
/// destination row.
///
/// The confidentiality case in its simplest form: the replica must not keep
/// content the source has removed.
#[test]
fn delete_through_row_store_propagates_on_sqlite() {
    let schema = synthetic_schema();
    let source = make_sqlite_storage(&schema);
    let destination = make_sqlite_storage(&schema);

    let doomed_id = Uuid::new_v4();
    let survivor_id = Uuid::new_v4();
    for id in [doomed_id, survivor_id] {
        source.row_store().insert("items", item_row(id, 0b0101)).expect("insert");
    }
    let full_cursor = replication::flush(&*source, &*destination, &schema).expect("flush");
    assert_eq!(destination.row_store().count("items", None).expect("count"), 2);

    let session = IncrementalReplicationSession::start(&*source, &schema);

    let doomed_pred =
        StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(doomed_id));
    source.row_store().delete("items", &doomed_pred).expect("delete");

    session.drain_channels();
    assert_eq!(
        session.dirty_set.pending_rescan_tables(),
        vec!["items".to_string()],
        "A value-less delete must mark its table for re-scan"
    );

    let outcome = session.sync(&*source, &*destination, full_cursor).expect("sync");
    assert!(outcome.is_complete());

    assert!(
        destination.row_store().query("items", Some(&doomed_pred), &[], None, None)
            .expect("query doomed").is_empty(),
        "The deleted row must be gone from the destination"
    );
    // The reconciliation must not overreach: a row the source still has is
    // not collateral damage.
    let survivor_pred =
        StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Uuid(survivor_id));
    assert_eq!(
        destination.row_store().query("items", Some(&survivor_pred), &[], None, None)
            .expect("query survivor").len(),
        1,
        "The row that survived at the source must survive at the destination"
    );
    assert_eq!(destination.row_store().count("items", None).expect("count"), 1);
}
