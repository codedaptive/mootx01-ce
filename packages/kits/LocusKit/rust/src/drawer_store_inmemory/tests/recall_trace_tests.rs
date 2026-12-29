// codechi:test zit
//! Recall traces: insert, get and mark used, the since and recent windowed reads, and the count.
use super::*;

// -----------------------------------------------------------------
// Recall trace
// -----------------------------------------------------------------

#[test]
fn recall_trace_insert_get_and_mark_used() {
    let store = open_store();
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
    let store = open_store();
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

#[test]
fn recent_recall_traces_windowed_filter() {
    let store = open_store();
    let before = RecallTraceItem::new("before", "d-a", "2024-01-01T00:00:00.000Z", None, 0);
    let at_since = RecallTraceItem::new("at-since", "d-b", "2024-06-01T00:00:00.000Z", None, 0);
    let inside = RecallTraceItem::new("inside", "d-c", "2024-09-01T00:00:00.000Z", None, 0);
    let at_now = RecallTraceItem::new("at-now", "d-d", "2024-12-01T00:00:00.000Z", None, 0);
    let after = RecallTraceItem::new("after", "d-e", "2025-01-01T00:00:00.000Z", None, 0);
    for item in &[&before, &at_since, &inside, &at_now, &after] {
        store.insert_recall_trace(item).unwrap();
    }
    let rows = store
        .recent_recall_traces("2024-06-01T00:00:00.000Z", "2024-12-01T00:00:00.000Z")
        .unwrap();
    let ids: Vec<&str> = rows.iter().map(|r| r.id.as_str()).collect();
    // Lower and upper bounds inclusive; "before" and "after" excluded.
    assert!(ids.contains(&"at-since"));
    assert!(ids.contains(&"inside"));
    assert!(ids.contains(&"at-now"));
    assert!(!ids.contains(&"before"));
    assert!(!ids.contains(&"after"));
}

#[test]
fn recent_recall_traces_empty_when_window_has_no_rows() {
    let store = open_store();
    store
        .insert_recall_trace(&RecallTraceItem::new(
            "old",
            "d-x",
            "2023-01-01T00:00:00.000Z",
            None,
            0,
        ))
        .unwrap();
    let rows = store
        .recent_recall_traces("2024-01-01T00:00:00.000Z", "2024-12-31T00:00:00.000Z")
        .unwrap();
    assert!(rows.is_empty());
}

#[test]
fn count_recall_traces_reports_total_including_used() {
    let store = open_store();
    assert_eq!(store.count_recall_traces().unwrap(), 0, "empty table → 0");

    for i in 1..=3u32 {
        store.insert_recall_trace(&RecallTraceItem::new(
            &format!("ct-{i}"),
            &format!("d-{i}"),
            "2024-06-01T00:00:00.000Z",
            None,
            0,
        )).unwrap();
    }
    store.mark_recall_trace_used("ct-2", NOW).unwrap();
    // count must include marked rows.
    assert_eq!(store.count_recall_traces().unwrap(), 3, "three rows total");
}
