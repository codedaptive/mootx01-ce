// codechi:test zit
//! A crash mid-build, and a flipped registry over a stale graph, recover to a served generation.

use super::*;

// ── crash mid-build recovery ─────────────────────────────────────────

/// if a crash occurs during shadow build (registry shows 'building'
/// but the transaction was never published), reopening the store serves the
/// OLD generation — the shadow rows are reclaimable but do not corrupt reads.
///
/// Simulated by: write serving vectors, begin_shadow, write shadow rows,
/// then reopen the store WITHOUT calling publish_shadow_generation.
/// A fresh store opened on the same SQLite file must serve the original
/// serving generation.
///
/// Falsification: removing the generation-mismatch guard in find_nearest_float
/// causes shadow rows to bleed into results on reopen.
#[test]
fn crash_mid_build_recovery_serves_old_generation() {
    let (_scratch, db) = tmp_db();

    // Phase A: write serving vectors, begin shadow, write shadow rows,
    // simulate crash (do NOT publish).
    let results_a: Vec<String>;
    {
        let store = open_store(&db);
        insert_float_vectors(&store, HNSW_THRESHOLD as usize + 2, 20);

        // Build HNSW so it's on disk for Phase B.
        store.rebuild_hnsw_index(MODEL_A).expect("rebuild");

        let probe: Vec<f32> = vec![0.5, 0.5, 0.1, 0.1];
        results_a = store
            .find_nearest_float(&probe, MODEL_A, 3, FloatMetric::Cosine)
            .expect("find serving")
            .into_iter()
            .map(|m| m.item_id)
            .collect();
        assert!(!results_a.is_empty());

        // Begin shadow and write shadow-tagged rows.
        store.begin_shadow_generation(&[MODEL_A]).expect("begin shadow");
        for i in 0..3 {
            let floats = vec![0.9 + i as f32 * 0.01, 0.0, 0.0, 0.0];
            store
                .add_payload(&format!("crash-shadow-{i}"), 0,
                    &VectorPayload::from_f32(&floats), MODEL_A, "v2", FILED_AT + 10)
                .expect("shadow write");
        }
        // Crash simulated: store dropped without publish.
    }

    // Phase B: reopen. Must serve the original generation.
    {
        let store_b = open_store(&db);

        let probe: Vec<f32> = vec![0.5, 0.5, 0.1, 0.1];
        let results_b: Vec<String> = store_b
            .find_nearest_float(&probe, MODEL_A, 5, FloatMetric::Cosine)
            .expect("find after crash-reopen")
            .into_iter()
            .map(|m| m.item_id)
            .collect();

        // Shadow-only items must NOT appear in results.
        for i in 0..3 {
            let shadow_id = format!("crash-shadow-{i}");
            assert!(
                !results_b.contains(&shadow_id),
                "shadow item {shadow_id} surfaced after crash-recovery reopen"
            );
        }

        // Original serving items must still appear.
        for id in &results_a {
            assert!(
                results_b.contains(id),
                "serving item {id} missing after crash-recovery reopen"
            );
        }
    }
}

// ── Completed publish and reopen (exact search below threshold) ─────────────

/// Publish completes, then the store is reopened and queried. No crash is
/// injected. The test writes HNSW_THRESHOLD + 2 serving vectors and builds the
/// serving graph, begins a shadow generation, writes one shadow row, and
/// publishes. The new serving generation then holds one row, below the HNSW
/// threshold, so the query is answered by exact search. The test asserts that
/// the new-generation row is returned after reopen.
#[test]
fn interrupt_flipped_registry_stale_graph_handled() {
    let (_scratch, db) = tmp_db();

    {
        let store_a = open_store(&db);

        // Write serving vectors.
        insert_float_vectors(&store_a, HNSW_THRESHOLD as usize + 2, 70);
        store_a.rebuild_hnsw_index(MODEL_A).expect("rebuild serving graph");

        // Shadow-swap: begin, write new items, publish.
        store_a.begin_shadow_generation(&[MODEL_A]).expect("begin shadow");
        let new_item_id = "new-gen-item-unique-71";
        store_a
            .add_payload(new_item_id, 0,
                &VectorPayload::from_f32(&[0.95, 0.05, 0.05, 0.05]),
                MODEL_A, "v2", FILED_AT + 20)
            .expect("shadow write");
        store_a.publish_shadow_generation(&[MODEL_A]).expect("publish");
        let _ = new_item_id;
    }

    let new_item_id_owned = "new-gen-item-unique-71";
    {
        let store_b = open_store(&db);
        // Reopen, then query. Results must contain the new-generation row.
        let probe: Vec<f32> = vec![0.95, 0.05, 0.05, 0.05];
        let results: Vec<String> = store_b
            .find_nearest_float(&probe, MODEL_A, 5, FloatMetric::Cosine)
            .expect("find after publish-reopen")
            .into_iter()
            .map(|m| m.item_id)
            .collect();

        assert!(
            results.contains(&new_item_id_owned.to_string()),
            "interrupt4b: new-generation item must be findable after reopen; results: {results:?}"
        );
    }
}
