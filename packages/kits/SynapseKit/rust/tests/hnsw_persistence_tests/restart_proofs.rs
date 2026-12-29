// codechi:test zit
//! Persist and restart; the absent-graph fallback.

use super::*;

// ── Persist and restart ─────────────────────────────────────────────────

/// After a rebuild, `hnsw_graph` has rows. A fresh store
/// opened on the same SQLite file loads the graph without rebuilding
/// (`hnsw_build_count == 0`) and returns results matching the original.
#[test]
fn persist_and_restart_proof() {
    let (_scratch, db_path) = scratch_db("vk_hp1");

    // ── Phase A: build and persist ────────────────────────────────────────────
    let query_floats: Vec<f32>;
    let results_a: Vec<String>;
    {
        let store_a = open_store(&db_path);
        insert_random_float_vectors(&store_a, N, 42);

        // Rebuild: re-inserts all vectors into a fresh HNSWIndex and persists.
        store_a.rebuild_hnsw_index(MODEL_ID).expect("rebuild");

        // Gate A: hnsw_graph table must have rows after rebuild.
        let row_count = store_a
            .hnsw_graph_row_count(MODEL_ID)
            .expect("row count");
        assert!(
            row_count > 0,
            "hnsw_graph row count should be > 0 after rebuild, got 0"
        );

        // build_count on store_a should be 1 from the rebuild above.
        let build_count_a = store_a.hnsw_build_count_for(MODEL_ID);
        assert_eq!(build_count_a, 1, "build count on store_a should be 1 after rebuild");

        // Run a query to capture reference results.
        let mut rng = SplitMix64HP::new(999);
        let q: Vec<f32> = (0..4).map(|_| rng.next_f32() * 2.0 - 1.0).collect();
        query_floats = q.clone();
        results_a = store_a
            .find_nearest_float(&q, MODEL_ID, 3, FloatMetric::Cosine)
            .expect("find nearest store_a")
            .into_iter()
            .map(|m| m.item_id)
            .collect();
        assert!(!results_a.is_empty(), "results_a should be non-empty");
    } // store_a dropped — simulates process exit.

    // ── Phase B: reopen on same SQLite file (process-restart simulation) ──────
    {
        let store_b = open_store(&db_path);

        // Gate B: build count must be 0 — the graph was LOADED, not rebuilt.
        let build_count_b = store_b.hnsw_build_count_for(MODEL_ID);
        assert_eq!(
            build_count_b, 0,
            "hnsw_build_count should be 0 after restart (load, not rebuild)"
        );

        // Results from store_b must match store_a.
        let results_b: Vec<String> = store_b
            .find_nearest_float(&query_floats, MODEL_ID, 3, FloatMetric::Cosine)
            .expect("find nearest store_b")
            .into_iter()
            .map(|m| m.item_id)
            .collect();

        assert_eq!(
            results_a, results_b,
            "results must match across restart"
        );
    }
}

// ── Absent-graph fallback ───────────────────────────────────────────────

/// A store with no persisted graph (hnsw_graph table empty) falls back
/// to exact scan immediately. `hnsw_build_count` stays 0 — no inline build
/// fires on the query path.
#[test]
fn absent_graph_fallback_proof() {
    let (_scratch, db_path) = scratch_db("vk_hp2");

    let store = open_store(&db_path);
    // Insert enough vectors to cross the threshold (HNSW_THRESHOLD = 10).
    insert_random_float_vectors(&store, N, 77);

    // Do NOT call rebuild_hnsw_index. The hnsw_graph table is empty.
    let row_count = store
        .hnsw_graph_row_count(MODEL_ID)
        .expect("row count");
    assert_eq!(row_count, 0, "hnsw_graph table should be empty before any rebuild");

    // Query should succeed via exact scan fallback — no panic, results non-empty.
    let mut rng = SplitMix64HP::new(888);
    let q: Vec<f32> = (0..4).map(|_| rng.next_f32() * 2.0 - 1.0).collect();
    let results = store
        .find_nearest_float(&q, MODEL_ID, 3, FloatMetric::Cosine)
        .expect("find nearest (fallback path)");
    assert!(!results.is_empty(), "exact-scan fallback should return results");

    // Gate D: no inline build should have fired on the query path.
    let build_count = store.hnsw_build_count_for(MODEL_ID);
    assert_eq!(
        build_count, 0,
        "hnsw_build_count should be 0 — no inline build on query path"
    );
}
