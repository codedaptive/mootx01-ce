// codechi:test zit
//! Write-mirror tests: interleaved writes mirror in commit order.

use super::*;

// ── Gates 1 and 2: the mirror follows the commit order ───────────

/// Gate 1: interleaved writes A then B leave the graph, the exact index and
/// the query answering B.
#[test]
fn interleaved_writes_mirror_commit_order() {
    let (_scratch, store, _) = seed_graph();
    write_interleaved(&store);
    assert_serves_b(&store, FloatMetric::Cosine, "gate 1 graph");
    assert_served_from_graph(&store, "gate 1");
    assert_serves_b(&store, FloatMetric::L2, "gate 1 exact index");
}

/// Gate 2a: interleaved writes A then B leave a loaded graph answering B.
#[test]
fn interleaved_writes_mirror_commit_order_loaded_graph() {
    let (_scratch, store, vectors) = seed_graph();
    let builds_before = store.hnsw_build_count_for(MODEL);
    // Drop the resident graph; the next cosine query loads the persisted topology.
    store.evict_float_indices();
    store.find_nearest_float(&vectors["item-0"], MODEL, 5, FloatMetric::Cosine).expect("load query");
    assert_served_from_graph(&store, "gate 2a setup");
    write_interleaved(&store);
    assert_serves_b(&store, FloatMetric::Cosine, "gate 2a graph");
    assert_served_from_graph(&store, "gate 2a");
    assert_serves_b(&store, FloatMetric::L2, "gate 2a exact index");
    assert_eq!(store.hnsw_build_count_for(MODEL), builds_before,
        "gate 2a: the graph must come from a load, never a rebuild");
}

/// Gate 2b: interleaved writes A then B leave the exact index answering B
/// below the HNSW threshold.
#[test]
fn interleaved_writes_mirror_commit_order_exact_index() {
    let (_scratch, store, _) = seed_exact();
    write_interleaved(&store);
    assert_serves_b(&store, FloatMetric::Cosine, "gate 2b cosine");
    assert_serves_b(&store, FloatMetric::L2, "gate 2b L2");
    assert!(store.float_index_resident(MODEL), "gate 2b: the exact index must stay resident");
}
