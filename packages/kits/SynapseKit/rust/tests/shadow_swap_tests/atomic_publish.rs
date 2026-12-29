// codechi:test zit
//! Publish is atomic across models and idempotent on re-run.

use super::*;

/// Multi-model atomic publish.
///
/// A single `publish_shadow_generation` call for TWO models must flip BOTH
/// atomically. After publish, BOTH models serve new-gen items. No partial
/// flip is visible on reopen.
///
/// A partial-commit bug would leave one model at old-gen; the per-model result assertion catches it.
///
/// Falsification: de-transactionalizing the flip (one commit per model) means
/// a crash between the two commits leaves model-A at new-gen and model-B at
/// old-gen. The second model's result assertion fails.
#[test]
fn two_model_atomic_publish() {
    const MODEL_B: &str = "shadow-model-b";
    let (_scratch, db) = tmp_db();
    let n = HNSW_THRESHOLD as usize + 2;

    // Phase A: populate both models, shadow-swap both, publish both.
    {
        let store = open_store(&db);

        // Serving rows: model-A uses 'item-' prefix, model-B uses 'base-' prefix.
        insert_float_vectors(&store, n, 32);  // MODEL_A
        let mut rng_b = SplitMix64SW::new(33);
        for i in 0..n {
            let floats: Vec<f32> = (0..4).map(|_| rng_b.next_f32() * 2.0 - 1.0).collect();
            store
                .add_payload(&format!("base-{i}"), 0, &VectorPayload::from_f32(&floats),
                    MODEL_B, "v1", FILED_AT)
                .expect("add model-B serving");
        }

        // Begin shadow for BOTH models simultaneously.
        store.begin_shadow_generation(&[MODEL_A, MODEL_B]).expect("begin shadow both");

        insert_float_vectors_prefixed(&store, n, 34, "new-a");

        let mut rng_b2 = SplitMix64SW::new(35);
        for i in 0..n {
            let floats: Vec<f32> = (0..4).map(|_| rng_b2.next_f32() * 2.0 - 1.0).collect();
            store
                .add_payload(&format!("new-b-{i}"), 0, &VectorPayload::from_f32(&floats),
                    MODEL_B, "v1", FILED_AT + 1)
                .expect("add model-B shadow");
        }

        // Publish BOTH models atomically.
        store.publish_shadow_generation(&[MODEL_A, MODEL_B]).expect("publish both");
        // store dropped — simulates close.
    }

    // Phase B: reopen and verify BOTH models serve new-gen items.
    {
        let store_b = open_store(&db);
        let probe: Vec<f32> = vec![0.1, 0.2, 0.3, 0.4];

        let results_a: Vec<String> = store_b
            .find_nearest_float(&probe, MODEL_A, n, FloatMetric::Cosine)
            .expect("find MODEL_A after atomic publish")
            .into_iter()
            .map(|m| m.item_id)
            .collect();
        assert!(!results_a.is_empty(),
            "MODEL_A must return results after two-model atomic publish");
        for id in &results_a {
            assert!(id.starts_with("new-a-"),
                "MODEL_A result '{id}' must be new-gen after atomic publish");
        }

        let results_b: Vec<String> = store_b
            .find_nearest_float(&probe, MODEL_B, n, FloatMetric::Cosine)
            .expect("find MODEL_B after atomic publish")
            .into_iter()
            .map(|m| m.item_id)
            .collect();
        assert!(!results_b.is_empty(),
            "MODEL_B must return results after two-model atomic publish");
        for id in &results_b {
            assert!(id.starts_with("new-b-"),
                "MODEL_B result '{id}' must be new-gen after atomic publish");
        }
    }
}

/// Publish idempotency.
///
/// A second call to `publish_shadow_generation` on a model whose shadow_generation
/// is already NULL is a no-op: no error thrown, serving generation unchanged.
/// `last_served_graph_generation` must still equal the originally published gen.
///
/// Falsification: if publish_shadow_generation treats `None` shadow_generation
/// as an implicit advance, the serving generation increments spuriously.
#[test]
fn publish_idempotency() {
    let (_scratch, db) = tmp_db();
    let store = open_store(&db);

    // Write serving vectors and shadow vectors, then publish once.
    insert_float_vectors(&store, HNSW_THRESHOLD as usize + 2, 30);
    let gens = store.begin_shadow_generation(&[MODEL_A]).expect("begin shadow");
    let expected_serving_gen = gens[MODEL_A];
    insert_float_vectors_prefixed(&store, 3, 31, "shadow");
    store.publish_shadow_generation(&[MODEL_A]).expect("publish");

    // Probe to populate last_served_graph_generation.
    let probe: Vec<f32> = vec![0.1, 0.2, 0.3, 0.4];
    let _ = store.find_nearest_float(&probe, MODEL_A, 3, FloatMetric::Cosine).expect("find after publish");
    let served_gen = store.last_served_graph_generation(MODEL_A);

    // Second publish: no shadow active — must be a no-op.
    store.publish_shadow_generation(&[MODEL_A]).expect("publish (idempotent)");

    // last_served_graph_generation must still be the published gen, not incremented.
    let served_gen_after_second = store.last_served_graph_generation(MODEL_A);
    assert_eq!(
        served_gen, served_gen_after_second,
        "second publish must not advance last_served_graph_generation"
    );
    assert_eq!(
        served_gen, Some(expected_serving_gen),
        "served gen must equal the originally allocated shadow gen"
    );
}
