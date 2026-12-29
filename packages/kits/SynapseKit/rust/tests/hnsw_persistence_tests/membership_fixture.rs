//! The membership fixture: the batch, the persisted graph, the self-match check and
//! the persisted rows.

use super::*;

// ── Load-time membership reconciliation ──────────────────────────────────────

pub(super) fn membership_batch() -> Vec<VectorPayloadInput> {
    [
        ("batch-z", [1.0, 0.0, 0.0, 0.0]),
        ("batch-a", [0.0, 1.0, 0.0, 0.0]),
        ("batch-m", [0.0, 0.0, -1.0, 0.0]),
        ("batch-b", [0.0, 0.0, 0.0, -1.0]),
    ]
    .into_iter()
    .map(|(item_id, vector)| VectorPayloadInput {
        item_id: item_id.to_string(),
        vector_index: 0,
        payload: VectorPayload::from_f32(&vector),
        model_id: MODEL_ID.to_string(),
        model_version: "1".to_string(),
        filed_at_ms: FILED_AT,
    })
    .collect()
}

pub(super) fn persist_membership_fixture(store: &VectorStore) {
    insert_random_float_vectors(store, N, 0x161_CAFE);
    store.rebuild_hnsw_index(MODEL_ID).expect("build fixture graph");
    store.flush().expect("flush fixture graph");
    assert!(store.hnsw_graph_row_count(MODEL_ID).expect("fixture row count") >= N);
    assert!(store.hnsw_index_resident(MODEL_ID));
}

pub(super) fn assert_membership_self_matches(store: &VectorStore, batch: &[VectorPayloadInput]) {
    let serving_gen = store.serving_generation(MODEL_ID).expect("serving generation");
    for input in batch {
        let probe = input.payload.as_f32_vec().expect("float probe");
        let hits = store
            .find_nearest_float(&probe, MODEL_ID, 1, FloatMetric::Cosine)
            .expect("query reconciled graph");
        assert!(store.hnsw_index_resident(MODEL_ID), "query must serve a loaded graph");
        assert_eq!(
            store.last_served_graph_generation(MODEL_ID),
            Some(serving_gen),
            "loaded graph must serve the serving generation"
        );
        assert_eq!(
            hits.first().map(|hit| hit.item_id.as_str()),
            Some(input.item_id.as_str()),
            "loaded graph must return newly written row {} as its own top hit",
            input.item_id
        );
        assert_eq!(hits[0].generation, serving_gen);
    }
}

pub(super) fn persisted_membership_rows(
    storage: &Arc<dyn Storage>,
) -> Vec<std::collections::BTreeMap<String, persistence_kit::TypedValue>> {
    use persistence_kit::{Column, OrderClause, StoragePredicate, TypedValue};
    storage
        .row_store()
        .query(
            "hnsw_graph",
            Some(&StoragePredicate::Eq(
                Column::new("hnsw_graph", "model_id"),
                TypedValue::Text(MODEL_ID.to_string()),
            )),
            &[
                OrderClause::ascending(Column::new("hnsw_graph", "node_idx")),
                OrderClause::ascending(Column::new("hnsw_graph", "layer")),
            ],
            None,
            None,
        )
        .expect("read persisted topology")
        .into_iter()
        .map(|row| row.values)
        .collect()
}
