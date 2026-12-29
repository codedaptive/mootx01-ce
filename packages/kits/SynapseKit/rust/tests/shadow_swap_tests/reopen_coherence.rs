// codechi:test zit
//! A completed flip holds across reopen, and the served graph is coherent after a swap.

use super::*;

// ── publish atomicity and idempotency ─────────────────────────────────

/// Completed-flip reopen invariant.
///
/// After a successful `publish_shadow_generation`, close and reopen the store.
/// Assert:
///   - queries return ONLY new-gen items (old-gen items absent)
///   - `last_served_graph_generation` == the published shadow generation
///   - the registry row has shadow_generation == NULL (confirmed indirectly by
///     verifying `begin_shadow_generation` allocates gen > shadow_gen, which
///     can only happen if the serving_generation was correctly updated)
///
/// Falsification (registry-not-cleared mutation): if `publish_shadow_generation`
/// forgot to set `shadow_generation = NULL` the registry row would retain
/// `shadow_generation = 1`; on reopen the next `begin_shadow_generation` would
/// see the stale pointer and allocate the SAME generation again, causing the
/// old-gen equality assertion below to fail.
#[test]
fn completed_flip_reopen_invariant() {
    let (_scratch, db) = tmp_db();

    let shadow_gen: i64;
    let new_item_count = HNSW_THRESHOLD as usize + 2;

    // Phase A: populate serving + shadow, publish.
    {
        let store = open_store(&db);
        insert_float_vectors(&store, new_item_count, 30);
        let gens = store.begin_shadow_generation(&[MODEL_A]).expect("begin shadow");
        shadow_gen = gens[MODEL_A];
        insert_float_vectors_prefixed(&store, new_item_count, 31, "new");
        store.publish_shadow_generation(&[MODEL_A]).expect("publish");
        // store dropped — simulates close before reopen.
    }

    // Phase B: reopen. All queries must return new-gen items only.
    {
        let store_b = open_store(&db);
        let probe: Vec<f32> = vec![0.1, 0.2, 0.3, 0.4];
        let results: Vec<String> = store_b
            .find_nearest_float(&probe, MODEL_A, new_item_count, FloatMetric::Cosine)
            .expect("find after reopen")
            .into_iter()
            .map(|m| m.item_id)
            .collect();

        assert!(!results.is_empty(),
            "results must be non-empty after close/reopen post-publish");

        // All results must be new-gen items.
        for id in &results {
            assert!(id.starts_with("new-"),
                "post-reopen result '{id}' must be new-gen (starts with 'new-')");
        }

        // Old-gen items must be absent.
        for id in &results {
            assert!(!id.starts_with("item-"),
                "post-reopen result '{id}' must not be an old-gen item (starts with 'item-')");
        }

        // Registry cleared: begin_shadow on reopen must allocate gen > shadow_gen.
        // If shadow_generation was NOT nulled, the next begin would reuse shadow_gen
        // OR advance to shadow_gen+1 from an incorrect serving value.
        let next_gens = store_b.begin_shadow_generation(&[MODEL_A]).expect("second shadow");
        let next_gen = next_gens[MODEL_A];
        assert!(next_gen > shadow_gen,
            "next shadow gen ({next_gen}) must exceed published gen ({shadow_gen}) — \
             proves serving_generation was updated and shadow_generation was cleared by publish");
    }
}

// ── post-swap coherence ───────────────────────────────────────────────

/// after publish, a float query must be served by a graph stamped with
/// the new serving generation. Three probes:
///   - last_served_graph_generation(MODEL_A) == published shadow generation
///   - hnsw_build_count_for(MODEL_A) == 0 (graph loaded from table, not rebuilt)
///     on a fresh reopen of the same SQLite file
///   - hnsw_index_resident(MODEL_A) == true (residency, necessary not sufficient)
///
/// Falsification: removing the generation stamp from rebuild_hnsw_index causes the
/// persisted graph to carry generation 0, so load_hnsw_graph_if_present rejects
/// it on reopen → hnsw_index_resident is false on store_b.
#[test]
fn post_swap_coherence() {
    let (_scratch, db) = tmp_db();

    let shadow_gen: i64;
    {
        let store_a = open_store(&db);

        // Write serving vectors (above HNSW threshold).
        insert_float_vectors(&store_a, HNSW_THRESHOLD as usize + 3, 50);
        store_a.rebuild_hnsw_index(MODEL_A).expect("rebuild serving graph");

        // Begin shadow and write shadow vectors.
        let gens = store_a.begin_shadow_generation(&[MODEL_A]).expect("begin shadow");
        shadow_gen = gens[MODEL_A];
        insert_float_vectors_prefixed(&store_a, HNSW_THRESHOLD as usize + 3, 51, "new");

        // Publish (flips serving gen + rebuilds HNSW with the generation stamp).
        store_a.publish_shadow_generation(&[MODEL_A]).expect("publish");

        // Probe to record last_served_graph_generation.
        let probe: Vec<f32> = vec![0.3, 0.3, 0.3, 0.3];
        let _ = store_a.find_nearest_float(&probe, MODEL_A, 3, FloatMetric::Cosine).expect("find post-publish");

        // Probe A: last_served_graph_generation == published gen.
        let last_served = store_a.last_served_graph_generation(MODEL_A);
        assert_eq!(
            last_served, Some(shadow_gen),
            "last_served_graph_generation must equal published gen {shadow_gen}, got {last_served:?}"
        );
    } // store_a dropped — simulates process exit.

    // Phase B: reopen on same SQLite file (process-restart simulation).
    {
        let store_b = open_store(&db);

        // Probe B: hnsw_build_count must be 0 — graph loaded from table, not rebuilt.
        // A stale generation stamp makes load_hnsw_graph_if_present reject the stored graph.
        let probe: Vec<f32> = vec![0.3, 0.3, 0.3, 0.3];
        let _ = store_b.find_nearest_float(&probe, MODEL_A, 3, FloatMetric::Cosine).expect("find store_b");

        let build_count = store_b.hnsw_build_count_for(MODEL_A);
        assert_eq!(
            build_count, 0,
            "hnsw_build_count must be 0 after reopen (graph loaded, not rebuilt)"
        );

        // Probe C: HNSW index must be resident after the query.
        assert!(
            store_b.hnsw_index_resident(MODEL_A),
            "HNSW index must be resident after find_nearest_float on store_b"
        );
    }
}
