// codechi:test zit
use super::*;

// T9: the store reports only tombstones among the candidates it is given.
#[test]
fn removed_content_ids_reports_only_tombstones_among_the_candidates() {
    let (_engine, storage) = tombstoned_fixture(true);
    let store = CorpusIndexStateStore::new(Arc::clone(&storage));
    let candidates: HashSet<String> = ["a", "b", "missing"]
        .iter()
        .map(|s| s.to_string())
        .collect();
    let removed = store
        .removed_content_ids(&candidates)
        .expect("removed content ids");
    let expected: HashSet<String> = ["a".to_string()].into_iter().collect();
    assert_eq!(removed, expected, "live b and never-indexed missing must not be reported");
    let none = store
        .removed_content_ids(&HashSet::new())
        .expect("removed content ids for empty input");
    assert!(none.is_empty(), "empty input must report nothing: {none:?}");
}

// K-379 clock gate: removal stamps the caller's instant, exactly, into the
// removed row's updated_at_millis. Ingest ran at NOW and removal at REMOVE_AT,
// so the row must read REMOVE_AT and nothing else (no wall clock, no NOW).
#[test]
fn k379_clock_gate_remove_content_stamps_the_caller_instant_into_updated_at() {
    let (_engine, storage) = tombstoned_fixture(false);
    let state = state_of(&storage, "a").expect("a keeps its tombstone");
    assert!(state.is_removed(), "a is not tombstoned");
    assert_eq!(
        state.updated_at_millis, REMOVE_AT,
        "removal stamped {} into a's row, not the caller's instant {REMOVE_AT}",
        state.updated_at_millis
    );
}
