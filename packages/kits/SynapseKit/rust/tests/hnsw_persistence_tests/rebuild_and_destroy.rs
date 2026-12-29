// codechi:test zit
//! A deleted vector is not returned after a rebuild; destroying all vectors leaves no
//! graph.

use super::*;

// ── Regression tests ─────────────────────────────────────────────────────────

// ── cache coherence — deleted vector not returned after rebuild ────────

/// after rebuilding the HNSW graph and then deleting a vector,
/// `find_nearest_float` must NOT return the deleted item.
///
/// `delete_vector` evicts `hnsw_indices[model_id]` alongside `float_indices[model_id]`.
/// The next query reloads from `hnsw_graph`; item-1's placeholder tombstone is excluded
/// because its float bytes are gone from `vectors`.
#[test]
fn deleted_vector_not_returned_after_rebuild() {
    let (_scratch, db_path) = scratch_db("vk_hca1");

    let victim_id = "item-1";

    // Build the HNSW graph so it is resident in memory.
    let store = open_store(&db_path);
    insert_random_float_vectors(&store, N, 0xCAFE_BABE_1234_5678);

    // Rebuild: builds graph in memory AND persists to hnsw_graph.
    store.rebuild_hnsw_index(MODEL_ID).expect("rebuild");

    // Verify HNSW is resident (baseline).
    assert!(
        store.hnsw_index_resident(MODEL_ID),
        "setup: HNSW must be resident after rebuild"
    );

    // Delete item-1 from the estate; this must evict hnsw_indices[MODEL_ID].
    store
        .delete_vector(victim_id, MODEL_ID)
        .expect("delete vector");

    // Probe near item-1's direction to maximise chance it would appear if
    // the stale HNSW graph is still resident.
    let mut rng = SplitMix64HP::new(0xCAFE_BABE_1234_5678);
    // Skip item-0's 4 floats.
    for _ in 0..4 { rng.next_f32(); }
    let probe: Vec<f32> = (0..4).map(|_| rng.next_f32() * 2.0 - 1.0).collect();

    let results: Vec<String> = store
        .find_nearest_float(&probe, MODEL_ID, N, FloatMetric::Cosine)
        .expect("find nearest")
        .into_iter()
        .map(|m| m.item_id)
        .collect();

    assert!(
        !results.contains(&victim_id.to_string()),
        "deleted '{}' must NOT appear in find_nearest_float; \
         the HNSW graph must be evicted on delete_vector. Got: {:?}",
        victim_id, results
    );
}

// ── destroy_all_vectors leaves no HNSW graph resident ────────────────

/// after `destroy_all_vectors`, the persisted `hnsw_graph` rows must be deleted
/// (durable state) and `find_nearest_float` must return empty results (memory state).
///
/// `destroy_all_vectors` deletes every `hnsw_graph` row in addition to clearing the
/// in-memory indices; the durable check is `hnsw_graph_row_count == 0` after destroy.
#[test]
fn destroy_all_vectors_leaves_no_graph() {
    let (_scratch, db_path) = scratch_db("vk_hca2");

    let store = open_store(&db_path);
    insert_random_float_vectors(&store, N, 0xDEAD_BEEF_CAFE_BABE);
    store.rebuild_hnsw_index(MODEL_ID).expect("rebuild");

    assert!(
        store.hnsw_index_resident(MODEL_ID),
        "setup: HNSW must be resident after rebuild"
    );

    // Full teardown.
    store.destroy_all_vectors().expect("destroy all vectors");

    // Durable gate: hnsw_graph rows must be gone from storage, not just evicted
    // from the in-memory index.
    let row_count = store
        .hnsw_graph_row_count(MODEL_ID)
        .expect("hnsw_graph_row_count after destroy");
    assert_eq!(
        row_count, 0,
        "hnsw_graph rows must be deleted by \
         destroy_all_vectors; pre-fix code only clears in-memory state, leaving {} \
         rows on disk.",
        row_count
    );

    // Memory gate: search must also return empty (confirms in-memory teardown).
    let mut rng = SplitMix64HP::new(111);
    let probe: Vec<f32> = (0..4).map(|_| rng.next_f32() * 2.0 - 1.0).collect();
    let results = store
        .find_nearest_float(&probe, MODEL_ID, N, FloatMetric::Cosine)
        .expect("find nearest after destroy");

    assert!(
        results.is_empty(),
        "find_nearest_float must return empty after destroy_all_vectors. Got {} results.",
        results.len()
    );
}
