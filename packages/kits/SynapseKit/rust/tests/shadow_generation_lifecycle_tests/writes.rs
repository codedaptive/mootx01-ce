//! Write fixtures the lifecycle tests share: serving rows, float rows, a publish, an HNSW graph row.

use super::*;

/// Insert `count` binary vectors for `model_id` at serving generation.
/// Item IDs are "srv-0" … "srv-(count-1)". Engrams have bit patterns seeded
/// from `seed` so that each item is distinct.
pub(super) fn insert_serving(store: &VectorStore, model_id: &str, count: usize, seed: u64) {
    for i in 0..count {
        let e = Engram::new(seed ^ (i as u64 * 0x1111_1111), 0, 0, 0);
        store
            .add_vector(&format!("srv-{i}"), &e, model_id, "v1", FILED_AT)
            .expect("add serving vector");
    }
}

/// Insert one Float32 row at the model's current write generation.
pub(super) fn add_float(
    store: &VectorStore,
    item_id: &str,
    floats: &[f32],
    model_id: &str,
    model_version: &str,
) {
    store
        .add_payload(
            item_id,
            0,
            &VectorPayload::from_f32(floats),
            model_id,
            model_version,
            FILED_AT,
        )
        .expect("add float payload");
}

/// One Float32 entry for a batch write through `add_payloads`.
pub(super) fn float_input(
    item_id: &str,
    floats: &[f32],
    model_id: &str,
    model_version: &str,
) -> VectorPayloadInput {
    VectorPayloadInput {
        item_id: item_id.to_string(),
        vector_index: 0,
        payload: VectorPayload::from_f32(floats),
        model_id: model_id.to_string(),
        model_version: model_version.to_string(),
        filed_at_ms: FILED_AT,
    }
}

/// Write OLD_ROWS at generation 0, open a shadow, write NEW_ROWS at generation 1,
/// publish, then drop the store. The caller reopens the database, which is the
/// cold path under test.
pub(super) fn seed_then_publish(path: &str, model_id: &str) {
    let store = open_store(path);
    for (id, v) in OLD_ROWS {
        add_float(&store, id, &v, model_id, "v1");
    }
    store
        .begin_shadow_generation(&[model_id])
        .expect("begin shadow");
    for (id, v) in NEW_ROWS {
        add_float(&store, id, &v, model_id, "v2");
    }
    store
        .publish_shadow_generation(&[model_id])
        .expect("publish shadow");
    drop(store);
}

/// Insert one `hnsw_graph` row for `model_id` at `generation` straight into the
/// row store. No public writer persists a graph at a building shadow
/// generation (shadow writes bypass the resident HNSW), so the reclaim
/// keep-set for `hnsw_graph` is gated by seeding rows directly. `node_idx` must
/// be unique per model: the table's key is (model_id, node_idx, layer).
pub(super) fn seed_hnsw_graph_row(storage: &Arc<dyn Storage>, model_id: &str, node_idx: i64, generation: i64) {
    let mut values = std::collections::BTreeMap::new();
    values.insert("model_id".to_string(), TypedValue::Text(model_id.to_string()));
    values.insert("node_idx".to_string(), TypedValue::Int(node_idx));
    values.insert("node_id".to_string(), TypedValue::Text(format!("seed-{node_idx}")));
    values.insert("layer".to_string(), TypedValue::Int(0));
    values.insert("neighbours".to_string(), TypedValue::Blob(vec![]));
    values.insert("generation".to_string(), TypedValue::Int(generation));
    storage
        .row_store()
        .insert("hnsw_graph", values)
        .expect("seed hnsw_graph row");
}
