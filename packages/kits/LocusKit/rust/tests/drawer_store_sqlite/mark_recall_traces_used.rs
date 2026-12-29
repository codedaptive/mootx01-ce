// codechi:test zit
//! `mark_recall_traces_used` and `count_recall_traces` on `SqliteDrawerStore`.

use locus_kit::drawer_store::DrawerStore;
use locus_kit::recall_trace_item::RecallTraceItem;

use super::support::{NOW, TempDb, open_sqlite};

// ---------------------------------------------------------------------------
// § 6b — mark_recall_traces_used + count_recall_traces (parity)
// ---------------------------------------------------------------------------

/// Bulk-mark flips the used bit on matching rows only, leaving out-of-window
/// and different-target rows untouched.
#[test]
fn mark_recall_traces_used_marks_only_matching_rows() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());

    // Five rows: two for target "drawer-A" in window, one outside, two for "drawer-B".
    let since = "2024-01-01T00:00:00.000Z";
    let now_ts = "2024-01-03T00:00:00.000Z";

    store.insert_recall_trace(&RecallTraceItem::new("t1", "drawer-A", "2024-01-01T00:00:00.000Z", None, 0)).unwrap();
    store.insert_recall_trace(&RecallTraceItem::new("t2", "drawer-A", "2024-01-02T00:00:00.000Z", None, 0)).unwrap();
    store.insert_recall_trace(&RecallTraceItem::new("t3", "drawer-A", "2024-01-04T00:00:00.000Z", None, 0)).unwrap(); // outside window
    store.insert_recall_trace(&RecallTraceItem::new("t4", "drawer-B", "2024-01-01T12:00:00.000Z", None, 0)).unwrap();
    store.insert_recall_trace(&RecallTraceItem::new("t5", "drawer-B", "2024-01-02T12:00:00.000Z", None, 0)).unwrap();

    let touched = store.mark_recall_traces_used("drawer-A", since, now_ts).unwrap();
    assert_eq!(touched, 2, "only two drawer-A rows are in the window");

    assert!(store.get_recall_trace("t1").unwrap().unwrap().used(), "t1 must be marked");
    assert!(store.get_recall_trace("t2").unwrap().unwrap().used(), "t2 must be marked");
    assert!(!store.get_recall_trace("t3").unwrap().unwrap().used(), "t3 (outside window) must NOT be marked");
    assert!(!store.get_recall_trace("t4").unwrap().unwrap().used(), "t4 (different target) must NOT be marked");
    assert!(!store.get_recall_trace("t5").unwrap().unwrap().used(), "t5 (different target) must NOT be marked");
}

/// Second call on already-marked rows returns 0 (idempotent).
#[test]
fn mark_recall_traces_used_is_idempotent() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());

    store.insert_recall_trace(&RecallTraceItem::new(
        "idem-1", "drawer-Y", "2024-01-02T00:00:00.000Z", None, 0,
    )).unwrap();

    let first = store.mark_recall_traces_used(
        "drawer-Y", "2024-01-01T00:00:00.000Z", "2024-01-03T00:00:00.000Z",
    ).unwrap();
    assert_eq!(first, 1);

    // Second call — already marked, must return 0.
    let second = store.mark_recall_traces_used(
        "drawer-Y", "2024-01-01T00:00:00.000Z", "2024-01-03T00:00:00.000Z",
    ).unwrap();
    assert_eq!(second, 0);
}

/// Unknown target returns Ok(0) without error.
#[test]
fn mark_recall_traces_used_unknown_target_returns_zero() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());
    let n = store.mark_recall_traces_used(
        "nonexistent", "2000-01-01T00:00:00.000Z", "2099-01-01T00:00:00.000Z",
    ).unwrap();
    assert_eq!(n, 0);
}

/// count_recall_traces returns total row count across all targets and used states.
#[test]
fn count_recall_traces_reports_total() {
    let db = TempDb::new();
    let store = open_sqlite(db.path());

    assert_eq!(store.count_recall_traces().unwrap(), 0, "empty table → 0");

    for i in 1..=3u32 {
        store.insert_recall_trace(&RecallTraceItem::new(
            &format!("ct-{i}"), &format!("drawer-{i}"),
            "2024-06-01T00:00:00.000Z", None, 0,
        )).unwrap();
    }

    // Mark one as used; count must still include it.
    store.mark_recall_trace_used("ct-2", NOW).unwrap();

    assert_eq!(store.count_recall_traces().unwrap(), 3, "three rows total");
}
