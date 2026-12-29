// codechi:test zit
//! Install-guard tests: gates 8 to 10, swap rebuild retries.

use super::*;

/// Gate 8 (SPEC B-13h): a write that overtakes the swap's first
/// rebuild attempt abandons that attempt, and the swap retries. The second
/// attempt takes a fresh stamp, reads the write, and installs and persists a
/// graph that holds it.
#[test]
fn swap_retries_rebuild_after_interleaved_write() {
    let swap = swap_with_probe(1);
    let store = &swap.store;
    assert_eq!(swap.attempts, 2,
        "the write abandons the first attempt and the second installs; got {} attempts", swap.attempts);
    assert!(store.hnsw_index_resident(MODEL), "gate 8: the second attempt's graph must be resident");
    assert_eq!(store.hnsw_build_count_for(MODEL), swap.builds_before + 1, "gate 8: exactly one attempt installs");
    assert_eq!(store.hnsw_resident_node_counts(MODEL), Some((COUNT + 1, COUNT + 1)),
        "the installed graph must hold the swapped rows and the interleaved write");
    assert!(store.hnsw_graph_row_count(MODEL).expect("graph rows") > 0, "gate 8: the installed graph is persisted");

    assert_eq!(top_hit(store, &attempt_vector(1)).as_deref(), Some("written-during-attempt-1"),
        "the write committed during the first attempt must be the top hit of its own vector");
    assert_served_from_graph(store, "gate 8");
    assert_eq!(top_hit(store, &swap.swapped["swapped-0"]).as_deref(), Some("swapped-0"),
        "a swapped row must be the top hit of its own vector");
}

/// Gate 9 (SPEC B-13h): a write that overtakes every attempt
/// abandons all three, and the swap stops there. No graph is installed or
/// persisted, and the exact index answers every query correctly: the new
/// generation's rows, the three written rows among them, and no retired row.
#[test]
fn swap_falls_to_exact_index_after_three_abandoned_rebuilds() {
    let swap = swap_with_probe(PROBE_CAP);
    let store = &swap.store;
    assert_eq!(swap.attempts, 3, "the swap must stop after three attempts; got {} attempts", swap.attempts);
    assert!(!store.hnsw_index_resident(MODEL), "gate 9: no attempt may install a graph");
    assert_eq!(store.hnsw_build_count_for(MODEL), swap.builds_before, "gate 9: no attempt installs");
    assert_eq!(store.hnsw_graph_row_count(MODEL).expect("graph rows"), 0,
        "gate 9: no graph is persisted for the new generation, and the retired one's rows are deleted");

    for n in 1..=3 {
        assert_eq!(top_hit(store, &attempt_vector(n)), Some(format!("written-during-attempt-{n}")),
            "the write committed during attempt {n} must be the top hit of its own vector");
    }
    assert_eq!(top_hit(store, &swap.swapped["swapped-0"]).as_deref(), Some("swapped-0"),
        "a swapped row must be the top hit of its own vector");
    let serving_gen = store.serving_generation(MODEL).expect("serving generation");
    let all = store.find_nearest_float(&swap.swapped["swapped-0"], MODEL, COUNT + 10, FloatMetric::Cosine)
        .expect("query");
    assert_eq!(all.len(), COUNT + 3, "every row of the new generation must answer; got {:?}", ids(&all));
    assert!(all.iter().all(|h| !h.item_id.starts_with("item-") && h.generation == serving_gen),
        "only the new generation may be served; got {:?}", ids(&all));
    assert!(!store.hnsw_index_resident(MODEL), "gate 9: the query path must not build a graph");
    assert!(store.float_index_resident(MODEL), "gate 9: the exact index must answer the queries");
}

/// Gate 10 (SPEC B-13h): a swap whose first rebuild attempt
/// installs runs no other attempt.
#[test]
fn swap_without_interference_runs_one_rebuild() {
    let swap = swap_with_probe(0);
    let store = &swap.store;
    assert_eq!(swap.attempts, 1, "an attempt that installs ends the swap; got {} attempts", swap.attempts);
    assert!(store.hnsw_index_resident(MODEL), "gate 10: the first attempt's graph must be resident");
    assert_eq!(store.hnsw_build_count_for(MODEL), swap.builds_before + 1, "gate 10: exactly one attempt installs");
    assert_eq!(store.hnsw_resident_node_counts(MODEL), Some((COUNT, COUNT)),
        "the installed graph must hold the swapped rows");
    assert_eq!(top_hit(store, &swap.swapped["swapped-0"]).as_deref(), Some("swapped-0"),
        "a swapped row must be the top hit of its own vector");
    assert_served_from_graph(store, "gate 10");
}
