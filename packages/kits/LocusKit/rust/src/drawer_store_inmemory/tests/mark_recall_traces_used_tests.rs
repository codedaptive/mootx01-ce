// codechi:test zit
//! `mark_recall_traces_used`: bulk marking in a window, idempotence and an unknown target.
use super::*;

#[test]
fn mark_recall_traces_used_bulk_marks_matching_window() {
    let store = open_store();
    // Three rows for target "dt-A": two inside window, one outside.
    store.insert_recall_trace(&RecallTraceItem::new(
        "bt1", "dt-A", "2024-01-01T00:00:00.000Z", None, 0,
    )).unwrap();
    store.insert_recall_trace(&RecallTraceItem::new(
        "bt2", "dt-A", "2024-01-02T00:00:00.000Z", None, 0,
    )).unwrap();
    store.insert_recall_trace(&RecallTraceItem::new(
        "bt3", "dt-A", "2024-01-04T00:00:00.000Z", None, 0,
    )).unwrap(); // outside window
    store.insert_recall_trace(&RecallTraceItem::new(
        "bt4", "dt-B", "2024-01-01T12:00:00.000Z", None, 0,
    )).unwrap(); // different target

    let touched = store.mark_recall_traces_used(
        "dt-A",
        "2024-01-01T00:00:00.000Z",
        "2024-01-03T00:00:00.000Z",
    ).unwrap();
    assert_eq!(touched, 2, "two rows inside window must be marked");

    assert!(store.get_recall_trace("bt1").unwrap().unwrap().used(), "bt1 must be marked");
    assert!(store.get_recall_trace("bt2").unwrap().unwrap().used(), "bt2 must be marked");
    assert!(!store.get_recall_trace("bt3").unwrap().unwrap().used(), "bt3 outside window");
    assert!(!store.get_recall_trace("bt4").unwrap().unwrap().used(), "bt4 different target");
}

#[test]
fn mark_recall_traces_used_is_idempotent() {
    let store = open_store();
    store.insert_recall_trace(&RecallTraceItem::new(
        "idem-x", "dt-X", "2024-06-01T00:00:00.000Z", None, 0,
    )).unwrap();
    let first = store.mark_recall_traces_used(
        "dt-X", "2024-01-01T00:00:00.000Z", "2025-01-01T00:00:00.000Z",
    ).unwrap();
    assert_eq!(first, 1);
    let second = store.mark_recall_traces_used(
        "dt-X", "2024-01-01T00:00:00.000Z", "2025-01-01T00:00:00.000Z",
    ).unwrap();
    assert_eq!(second, 0, "second call on already-marked row must return 0");
}

#[test]
fn mark_recall_traces_used_unknown_target_returns_zero() {
    let store = open_store();
    let n = store.mark_recall_traces_used(
        "no-such-target",
        "2000-01-01T00:00:00.000Z",
        "2099-01-01T00:00:00.000Z",
    ).unwrap();
    assert_eq!(n, 0);
}
