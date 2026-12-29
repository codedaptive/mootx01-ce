// codechi:test rit
//! HCF-3: a corrupt store-layer row falls back to the exact scan.

use super::*;

// ── store-layer corrupt row falls back to exact scan ─────────────

/// a corrupt `hnsw_graph` row makes `query_hnsw_graph_rows` abandon the
/// whole load, so `hnsw_index_resident` stays false and `find_nearest_float` falls back
/// to an exact scan.
///
/// The bad row is written directly to the `hnsw_graph` SQLite table via the storage
/// `RowStore`, exercising the store-layer decode path.
#[test]
fn hcf3_store_layer_corrupt_row_falls_back_to_exact_scan() {
    use synapsekit::engine::hnsw_index::HNSW_MAX_PERSISTED_LAYER;
    use persistence_kit::TypedValue;
    use std::collections::BTreeMap;

    // Use MODEL_ID ("hnsw-persist-model") so insert_random_float_vectors inserts
    // into the same partition that rebuild_hnsw_index and find_nearest_float query.
    let (_scratch, db_path) = scratch_db("vk_hcf3");

    // Retain an Arc reference so we can insert rows directly into hnsw_graph.
    let storage = make_sqlite_storage(&db_path);
    let store = VectorStore::open_with_hnsw_threshold(storage.clone(), HNSW_THRESHOLD)
        .expect("open store");

    // Insert N items and rebuild to persist the graph for MODEL_ID.
    insert_random_float_vectors(&store, N, 0xF3_CAFE_BABE_1234);
    store.rebuild_hnsw_index(MODEL_ID).expect("rebuild");
    assert!(
        store.hnsw_index_resident(MODEL_ID),
        "setup: HNSW must be resident after rebuild"
    );

    // Poison: insert one bad hnsw_graph row directly into storage.
    // node_idx=99999 avoids primary-key conflict with the valid rows [0..N-1].
    // layer = HNSW_MAX_PERSISTED_LAYER + 1 triggers the bounds check in the store-layer
    // decode loop, which returns `Ok(Vec::new())` and abandons the load.
    let mut values = BTreeMap::new();
    values.insert("model_id".to_string(),   TypedValue::Text(MODEL_ID.to_string()));
    values.insert("node_idx".to_string(),   TypedValue::Int(99_999));
    values.insert("node_id".to_string(),    TypedValue::Text("_poison_".to_string()));
    values.insert("layer".to_string(),      TypedValue::Int((HNSW_MAX_PERSISTED_LAYER + 1) as i64));
    values.insert("neighbours".to_string(), TypedValue::Blob(vec![]));
    storage.row_store().insert("hnsw_graph", values)
        .expect("insert poison row");

    // delete_vector evicts the resident HNSW lane without touching hnsw_graph rows.
    // The next find_nearest_float must reload from hnsw_graph — where it encounters
    // the poison row.
    store.delete_vector("item-1", MODEL_ID).expect("delete vector");

    // Probe with a fresh vector.
    // 0xDEAD_BEEF_1234_5678 is a 64-bit seed; the probe only needs to be
    // deterministic and distinct from the corpus seed (0xF3_CAFE_BABE_1234).
    let mut rng = SplitMix64HP::new(0xDEAD_BEEF_1234_5678);
    let probe: Vec<f32> = (0..4).map(|_| rng.next_f32() * 2.0 - 1.0).collect();

    let results = store
        .find_nearest_float(&probe, MODEL_ID, N, FloatMetric::Cosine)
        .expect("find nearest");

    // Poison row → Ok(Vec::new()) → load abandoned → hnsw_index_resident=false.
    assert!(
        !store.hnsw_index_resident(MODEL_ID),
        "poison hnsw_graph row (layer={}) \
         must cause the WHOLE graph load to be abandoned. Pre-fix: `continue` skips \
         the bad row and loads a partial graph (resident=true). Post-fix: \
         `return Ok(Vec::new())` abandons the load (resident=false).",
        HNSW_MAX_PERSISTED_LAYER + 1
    );
    assert!(
        !results.is_empty(),
        "exact scan fallback must return results from the remaining {} items",
        N - 1
    );
    assert!(
        !results.iter().any(|m| m.item_id == "item-1"),
        "deleted item-1 must not appear in exact scan results"
    );
}
