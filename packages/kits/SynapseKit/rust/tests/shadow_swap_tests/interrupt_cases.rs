// codechi:test zit
//! Interrupted-lifecycle cases: partial shadow rows, and recall across a swap.

use super::*;

// ── Crash mid shadow build (partial shadow rows) ─────────────────────────────

/// Crash mid shadow build: the exact on-disk state a kill during shadow build would leave:
/// partial shadow rows written + registry 'building'. Reopen asserts the store
/// serves the old generation and shadow items are invisible.
///
/// Constructed by: writing serving rows, begin_shadow, writing SOME shadow rows,
/// then reopening WITHOUT calling publish.
#[test]
fn interrupt_crash_mid_build_partial_shadow_rows() {
    let (_scratch, db) = tmp_db();

    let serving_item_ids: Vec<String>;
    {
        let store = open_store(&db);
        insert_float_vectors(&store, HNSW_THRESHOLD as usize + 2, 60);
        store.rebuild_hnsw_index(MODEL_A).expect("rebuild");

        let probe: Vec<f32> = vec![0.1, 0.2, 0.3, 0.4];
        serving_item_ids = store
            .find_nearest_float(&probe, MODEL_A, 3, FloatMetric::Cosine)
            .expect("serving results")
            .into_iter()
            .map(|m| m.item_id)
            .collect();

        store.begin_shadow_generation(&[MODEL_A]).expect("begin shadow");
        // Write only partial shadow rows (interrupted before all N are written).
        for i in 0..2 {
            store
                .add_payload(&format!("partial-shadow-{i}"), 0,
                    &VectorPayload::from_f32(&[0.8, 0.1, 0.05, 0.05]),
                    MODEL_A, "v2", FILED_AT + 5)
                .expect("partial shadow write");
        }
        // Crash: store dropped without publish.
    }

    {
        let store2 = open_store(&db);
        let probe: Vec<f32> = vec![0.1, 0.2, 0.3, 0.4];
        let results: Vec<String> = store2
            .find_nearest_float(&probe, MODEL_A, 5, FloatMetric::Cosine)
            .expect("find after partial-build crash")
            .into_iter()
            .map(|m| m.item_id)
            .collect();

        // Partial shadow items must not surface.
        for i in 0..2 {
            let id = format!("partial-shadow-{i}");
            assert!(
                !results.contains(&id),
                "interrupt4a: partial shadow item {id} surfaced after crash reopen"
            );
        }
        // Original serving items must still be present.
        for id in &serving_item_ids {
            assert!(
                results.contains(id),
                "interrupt4a: serving item {id} missing after crash reopen"
            );
        }
    }
}

// ── Recall unchanged across swap ──────────────────────────────────────────────

/// Recall across a swap: the recall contract — same query against the same item content,
/// same result set before shadow build and after publish. This asserts the swap
/// does not discard or corrupt existing items: if the new shadow generation
/// contains ALL the same items as the serving generation (no deletions), the
/// top-K results must be identical.
#[test]
fn interrupt_recall_unchanged_across_swap() {
    let (_scratch, db) = tmp_db();
    let store = open_store(&db);

    // Write N vectors (serving generation).
    let n = HNSW_THRESHOLD as usize + 3;
    let seed = 90u64;
    insert_float_vectors(&store, n, seed);
    store.rebuild_hnsw_index(MODEL_A).expect("rebuild");

    // Capture results before shadow build.
    let probe: Vec<f32> = vec![0.5, 0.3, 0.2, 0.1];
    let results_before: Vec<String> = store
        .find_nearest_float(&probe, MODEL_A, 3, FloatMetric::Cosine)
        .expect("find before shadow")
        .into_iter()
        .map(|m| m.item_id)
        .collect();
    assert!(!results_before.is_empty(), "interrupt4d: results before shadow must be non-empty");

    // Build shadow with the IDENTICAL set of items (content unchanged).
    let batch: Vec<VectorPayloadInput> = {
        let mut rng = SplitMix64SW::new(seed); // same seed → same vectors
        (0..n)
            .map(|i| {
                let floats: Vec<f32> = (0..4).map(|_| rng.next_f32() * 2.0 - 1.0).collect();
                float_input(&format!("item-{i}"), &floats)
            })
            .collect()
    };
    store.begin_shadow_generation(&[MODEL_A]).expect("begin shadow");
    store.add_payloads(&batch).expect("shadow add_payloads");
    store.publish_shadow_generation(&[MODEL_A]).expect("publish");

    // Capture results after swap.
    let results_after: Vec<String> = store
        .find_nearest_float(&probe, MODEL_A, 3, FloatMetric::Cosine)
        .expect("find after swap")
        .into_iter()
        .map(|m| m.item_id)
        .collect();

    // Recall must be unchanged: same items, same order.
    assert_eq!(
        results_before, results_after,
        "interrupt4d: recall changed across swap — \
         before: {results_before:?}, after: {results_after:?}"
    );
}
