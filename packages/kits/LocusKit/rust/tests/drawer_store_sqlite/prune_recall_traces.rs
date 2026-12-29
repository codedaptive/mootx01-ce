// codechi:test zit
//! `prune_recall_traces` on `SqliteDrawerStore`.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::recall_trace_item::RecallTraceItem;

use super::support::{TempDb, open_sqlite};

// ---------------------------------------------------------------------------
// § 6c — prune_recall_traces (parity)
// ---------------------------------------------------------------------------

/// prune_recall_traces deletes rows with recalledAt strictly before cutoff.
#[test]
fn prune_recall_traces_removes_rows_before_cutoff() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());

    store.insert_recall_trace(&RecallTraceItem::new(
        "p-old1", "d-1", "2024-01-01T00:00:00.000Z", None, 0,
    )).unwrap();
    store.insert_recall_trace(&RecallTraceItem::new(
        "p-old2", "d-2", "2024-06-01T00:00:00.000Z", None, 0,
    )).unwrap();
    store.insert_recall_trace(&RecallTraceItem::new(
        "p-keep", "d-3", "2024-12-01T00:00:00.000Z", None, 0,
    )).unwrap();

    // Canonical UTC ISO8601 strings order lexicographically in time order (dates are TEXT).
    // Cutoff is the exact timestamp of the kept row; only rows strictly before it are deleted.
    let deleted = store.prune_recall_traces("2024-12-01T00:00:00.000Z").unwrap();
    assert_eq!(deleted, 2, "two rows before cutoff must be deleted");

    assert!(store.get_recall_trace("p-keep").unwrap().is_some(), "kept row must survive");
    assert!(store.get_recall_trace("p-old1").unwrap().is_none(), "p-old1 pruned");
    assert!(store.get_recall_trace("p-old2").unwrap().is_none(), "p-old2 pruned");
}

/// prune_recall_traces returns 0 when no rows are before the cutoff.
#[test]
fn prune_recall_traces_nothing_to_prune_returns_zero() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());

    store.insert_recall_trace(&RecallTraceItem::new(
        "recent", "d-r", "2025-06-01T00:00:00.000Z", None, 0,
    )).unwrap();
    let deleted = store.prune_recall_traces("2020-01-01T00:00:00.000Z").unwrap();
    assert_eq!(deleted, 0);
    assert!(store.get_recall_trace("recent").unwrap().is_some());
}

/// prune_recall_traces on an empty table returns 0.
#[test]
fn prune_recall_traces_empty_table_returns_zero() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let deleted = store.prune_recall_traces("2099-01-01T00:00:00.000Z").unwrap();
    assert_eq!(deleted, 0);
}
