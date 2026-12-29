// codechi:test zit
//! The resident graph after a swap: a batch write under DiskBacked, and a standalone rebuild.

use super::*;

// ── Batch write after a swap keeps the resident graph ─────────────────────────

/// A float batch updates the graph installed by a publish under `DiskBacked`.
#[test]
fn batch_write_after_swap_keeps_resident_graph_under_disk_backed() {
    let (_scratch, db) = tmp_db();
    let store = open_store_disk_backed(&db);
    // Above the threshold so the publish builds a graph.
    let count = HNSW_THRESHOLD as usize + 3;

    insert_float_vectors_prefixed(&store, count, 92, "old");
    store.begin_shadow_generation(&[MODEL_A]).expect("begin shadow");
    insert_float_vectors_prefixed(&store, count, 93, "new");
    store.publish_shadow_generation(&[MODEL_A]).expect("publish");

    assert!(store.hnsw_index_resident(MODEL_A),
        "precondition: publish_shadow_generation must leave a resident graph under DiskBacked");

    // Mixed signs keep the replacement apart from every corpus row.
    let replacement = [-0.5_f32, 0.5, 0.5, -0.5];
    let replaced_id = "new-0";
    let old_bytes = store
        .get_payload(replaced_id, 0, MODEL_A)
        .expect("read the row to replace")
        .expect("the row to replace is present")
        .as_f32_vec()
        .expect("float32 payload");
    store
        .add_payloads(&[VectorPayloadInput {
            item_id: replaced_id.to_string(),
            vector_index: 0,
            payload: VectorPayload::from_f32(&replacement),
            model_id: MODEL_A.to_string(),
            model_version: "v1".to_string(),
            filed_at_ms: FILED_AT + 100,
        }])
        .expect("batch-replace a row's vector");

    assert!(store.hnsw_index_resident(MODEL_A),
        "a float batch must keep the model's resident graph under DiskBacked");

    // The replaced row answers its new vector at distance ~0.
    let replaced_hit = store
        .find_nearest_float(&replacement, MODEL_A, 1, FloatMetric::Cosine)
        .expect("probe the replaced row")
        .into_iter()
        .next()
        .map(|m| (m.item_id, m.distance));
    assert!(
        replaced_hit.as_ref().is_some_and(|(id, d)| id == replaced_id && *d <= 1),
        "the replaced row must be served by its new vector; top hit was {replaced_hit:?}"
    );
    // The old bytes are not served.
    let old_bytes_served = store
        .find_nearest_float(&old_bytes, MODEL_A, count + 1, FloatMetric::Cosine)
        .expect("probe the old bytes")
        .iter()
        .any(|m| m.item_id == replaced_id && m.distance <= 1);
    assert!(!old_bytes_served, "the replaced row's old bytes must not be served");
}

// ── Rebuild after a swap ─────────────────────────────────────

/// Rebuild after a shadow swap: calling rebuild_hnsw_index (a standalone rebuild) after a shadow swap
/// must advance hnsw_build_count and produce a graph stamped with the current
/// serving generation.
///
/// Falsification: if rebuild_hnsw_index fails to stamp the new serving gen,
/// the persisted graph carries the wrong generation and
/// load_hnsw_graph_if_present rejects it on the next reopen.
#[test]
fn interrupt_theta_after_swap_rebuild() {
    let (_scratch, db) = tmp_db();

    {
        let store = open_store(&db);
        insert_float_vectors(&store, HNSW_THRESHOLD as usize + 2, 80);
        store.rebuild_hnsw_index(MODEL_A).expect("first rebuild (serving)");
        assert_eq!(store.hnsw_build_count_for(MODEL_A), 1, "build count after first rebuild");

        // Shadow-swap.
        store.begin_shadow_generation(&[MODEL_A]).expect("begin shadow");
        insert_float_vectors_prefixed(&store, HNSW_THRESHOLD as usize + 2, 81, "theta");
        store.publish_shadow_generation(&[MODEL_A]).expect("publish");

        // Explicit rebuild after swap.
        // build count should advance (publish already rebuilds once inside; this is a second build).
        let count_before_theta = store.hnsw_build_count_for(MODEL_A);
        store.rebuild_hnsw_index(MODEL_A).expect("THETA rebuild after swap");
        let count_after_theta = store.hnsw_build_count_for(MODEL_A);
        assert_eq!(
            count_after_theta, count_before_theta + 1,
            "interrupt4c: THETA rebuild must advance hnsw_build_count"
        );
    }

    // Reopen: the rebuilt graph must be loadable.
    {
        let store_b = open_store(&db);
        let probe: Vec<f32> = vec![0.1, 0.1, 0.1, 0.1];
        let _ = store_b.find_nearest_float(&probe, MODEL_A, 3, FloatMetric::Cosine).expect("find after THETA reopen");
        assert!(
            store_b.hnsw_index_resident(MODEL_A),
            "interrupt4c: HNSW must be resident after THETA-rebuilt graph is loaded on reopen"
        );
        assert_eq!(
            store_b.hnsw_build_count_for(MODEL_A), 0,
            "interrupt4c: build count must be 0 on reopen (graph loaded, not rebuilt)"
        );
    }
}
