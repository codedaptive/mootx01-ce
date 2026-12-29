// codechi:test zit
//! No delete resurrection across a reopen.

use super::*;

// ── No delete resurrection ──────────────────────────────────────────────

/// Tombstone a vector while the graph is on disk. Reopen a fresh store.
/// The deleted item must NOT appear in search results (graph load excludes
/// nodes whose float vector is absent from the `vectors` table).
#[test]
fn delete_resurrection_proof() {
    let (_scratch, db_path) = scratch_db("vk_hp3");

    let victim_id = "item-1";

    // ── Phase A: build, persist, then delete the victim ───────────────────────
    {
        let store_a = open_store(&db_path);
        insert_random_float_vectors(&store_a, N, 55);

        // Rebuild and persist the graph.
        store_a.rebuild_hnsw_index(MODEL_ID).expect("rebuild");

        // Delete the victim from the vectors table.
        store_a
            .delete_vector(victim_id, MODEL_ID)
            .expect("delete vector");
    } // store_a dropped — simulates process exit.

    // ── Phase B: reopen and verify victim is excluded ─────────────────────────
    {
        let store_b = open_store(&db_path);

        // Query with k = N to maximise recall and catch any resurrection.
        let mut rng = SplitMix64HP::new(777);
        let q: Vec<f32> = (0..4).map(|_| rng.next_f32() * 2.0 - 1.0).collect();
        let results: Vec<String> = store_b
            .find_nearest_float(&q, MODEL_ID, N, FloatMetric::Cosine)
            .expect("find nearest store_b")
            .into_iter()
            .map(|m| m.item_id)
            .collect();

        assert!(
            !results.contains(&victim_id.to_string()),
            "deleted item '{}' must NOT appear in results after restart; got {:?}",
            victim_id,
            results
        );

        // Pin the PATH, positively: a graph must be RESIDENT after the query —
        // build count 0 alone is satisfied by the fallback scan too (the
        // absent-graph test's premise), so it cannot distinguish loaded-graph
        // from fallback.
        assert!(
            store_b.hnsw_index_resident(MODEL_ID),
            "path pin: an HNSW graph must be resident after the query — otherwise the exclusion came from the fallback scan"
        );
        // And no rebuild produced it: resident + build count 0 = loaded.
        assert_eq!(
            store_b.hnsw_build_count_for(MODEL_ID),
            0,
            "path pin: the resident graph must come from loaded rows, never a rebuild"
        );
    }
}
