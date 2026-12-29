// codechi:test zit
//! Recall trace insert, get and since-reads on `SqliteDrawerStore`.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::error::LocusKitError;
use locus_kit::recall_trace_item::RecallTraceItem;

use super::support::{NOW, TempDb, open_sqlite};

// ---------------------------------------------------------------------------
// § 6 — Recall trace (parity)
// ---------------------------------------------------------------------------

#[test]
fn recall_trace_insert_get_and_mark_used() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let item = RecallTraceItem::new(
        "trace-1",
        "drawer-1",
        "2024-01-01T00:00:00.000Z",
        Some(0.75),
        0,
    );
    store.insert_recall_trace(&item).unwrap();
    let back = store.get_recall_trace("trace-1").unwrap().unwrap();
    assert!(!back.used());
    store.mark_recall_trace_used("trace-1", NOW + 5).unwrap();
    let after = store.get_recall_trace("trace-1").unwrap().unwrap();
    assert!(after.used());
    // Idempotent.
    store.mark_recall_trace_used("trace-1", NOW + 6).unwrap();
    // Missing id surfaces RecallTraceItemNotFound.
    let err = store
        .mark_recall_trace_used("missing", NOW + 7)
        .unwrap_err();
    match err {
        LocusKitError::RecallTraceItemNotFound { id } => assert_eq!(id, "missing"),
        other => panic!("expected RecallTraceItemNotFound, got {:?}", other),
    }
}

#[test]
fn recall_trace_since_filters_and_orders_ascending() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let early = RecallTraceItem::new("early", "d-a", "2024-01-01T00:00:00.000Z", None, 0);
    let mid = RecallTraceItem::new("mid", "d-b", "2024-06-01T00:00:00.000Z", None, 0);
    let late = RecallTraceItem::new("late", "d-c", "2024-12-01T00:00:00.000Z", None, 0);
    store.insert_recall_trace(&early).unwrap();
    store.insert_recall_trace(&late).unwrap();
    store.insert_recall_trace(&mid).unwrap();
    let rows = store
        .recall_trace_since("2024-06-01T00:00:00.000Z")
        .unwrap();
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    assert_eq!(ids, vec!["mid", "late"]);
}
