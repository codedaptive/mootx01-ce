// codechi:test zit
//! `prune_recall_traces`: removes the rows before the cutoff and returns how many it removed.
use super::*;

#[test]
fn prune_recall_traces_removes_rows_before_cutoff() {
    let store = open_store();
    // Insert three rows at different timestamps.
    store.insert_recall_trace(&RecallTraceItem::new(
        "p-old1", "d-1", "2024-01-01T00:00:00.000Z", None, 0,
    )).unwrap();
    store.insert_recall_trace(&RecallTraceItem::new(
        "p-old2", "d-2", "2024-06-01T00:00:00.000Z", None, 0,
    )).unwrap();
    store.insert_recall_trace(&RecallTraceItem::new(
        "p-keep", "d-3", "2024-12-01T00:00:00.000Z", None, 0,
    )).unwrap();

    // Prune rows strictly before 2024-12-01 (ISO8601 lexicographic < is
    // numerically correct for canonical UTC strings — fleet date rule).
    let deleted = store.prune_recall_traces("2024-12-01T00:00:00.000Z").unwrap();
    assert_eq!(deleted, 2, "two rows before cutoff must be deleted");

    // The kept row survives.
    assert!(store.get_recall_trace("p-keep").unwrap().is_some(), "p-keep must survive");
    // The pruned rows are gone.
    assert!(store.get_recall_trace("p-old1").unwrap().is_none(), "p-old1 must be pruned");
    assert!(store.get_recall_trace("p-old2").unwrap().is_none(), "p-old2 must be pruned");
}

#[test]
fn prune_recall_traces_returns_zero_when_nothing_to_prune() {
    let store = open_store();
    store.insert_recall_trace(&RecallTraceItem::new(
        "recent", "d-r", "2025-06-01T00:00:00.000Z", None, 0,
    )).unwrap();
    // Cutoff in the past — nothing qualifies.
    let deleted = store.prune_recall_traces("2020-01-01T00:00:00.000Z").unwrap();
    assert_eq!(deleted, 0);
    // Row is still present.
    assert!(store.get_recall_trace("recent").unwrap().is_some());
}

#[test]
fn prune_recall_traces_empty_table_returns_zero() {
    let store = open_store();
    let deleted = store.prune_recall_traces("2099-01-01T00:00:00.000Z").unwrap();
    assert_eq!(deleted, 0);
}
