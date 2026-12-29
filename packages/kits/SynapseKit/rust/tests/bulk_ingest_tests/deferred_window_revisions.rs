// codechi:test rit
//! In a deferred window both rows of one item id survive, and revisions publish only
//! the final model version.

use super::*;

/// Same-itemID records survive in a deferred memory-only window and both
/// are retrievable after publish. Verifies that the deferred write path keeps
/// both entries as well as the immediate path.
#[test]
fn deferred_window_same_item_id_both_survive() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    open_schema(&storage);
    let store = VectorStore::new_no_sidecar(storage);

    store.begin_deferred_index().expect("begin");

    // Two distinct vectors under the same item_id, different vector_index.
    let batch = vec![
        VectorPayloadInput {
            item_id: "shared-item".to_string(),
            vector_index: 0,
            payload: VectorPayload::from_engram(&Engram::new(0, 0, 0, 0)),
            model_id: "test-model".to_string(),
            model_version: "1".to_string(),
            filed_at_ms: FILED_AT,
        },
        VectorPayloadInput {
            item_id: "shared-item".to_string(),
            vector_index: 1,
            payload: VectorPayload::from_engram(&Engram::new(1, 0, 0, 0)),
            model_id: "test-model".to_string(),
            model_version: "1".to_string(),
            filed_at_ms: FILED_AT,
        },
    ];
    store.add_payloads(&batch).expect("add_payloads");
    store.publish_resident_index().expect("publish");

    // Query with the zero-vector — both slots must be in the k=4 result.
    // vector_index=0 encodes Engram(0,0,0,0) → distance 0 to zero-probe.
    // vector_index=1 encodes Engram(1,0,0,0) → distance 1 to zero-probe.
    let zero = Engram::new(0, 0, 0, 0);
    let hits = store.find_nearest(&zero, "test-model", 4).expect("find");
    assert_eq!(hits.len(), 2, "both same-item_id entries must survive after publish");
    // Both hits share the same item_id; distinguish them by Hamming distance.
    assert_eq!(hits[0].item_id, "shared-item");
    assert_eq!(hits[0].distance, 0, "zero-vector slot must rank first (dist=0)");
    assert_eq!(hits[1].item_id, "shared-item");
    assert_eq!(hits[1].distance, 1, "one-bit-set slot must rank second (dist=1)");
}

#[test]
fn deferred_revisions_publish_only_final_model_version() {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    open_schema(&storage);
    let store = VectorStore::new_no_sidecar(storage);

    store.begin_deferred_index().expect("begin");
    store.add_payloads(&[VectorPayloadInput {
        item_id: "versioned".to_string(),
        vector_index: 0,
        payload: VectorPayload::from_engram(&Engram::new(0, 0, 0, 0)),
        model_id: "test-model".to_string(),
        model_version: "1".to_string(),
        filed_at_ms: FILED_AT,
    }]).expect("add v1");
    store.add_payloads(&[VectorPayloadInput {
        item_id: "versioned".to_string(),
        vector_index: 0,
        payload: VectorPayload::from_engram(&Engram::new(7, 0, 0, 0)),
        model_id: "test-model".to_string(),
        model_version: "2".to_string(),
        filed_at_ms: FILED_AT,
    }]).expect("add v2");
    store.publish_resident_index().expect("publish");

    let hits = store
        .find_nearest(&Engram::new(7, 0, 0, 0), "test-model", 10)
        .expect("find");
    assert_eq!(hits.len(), 1);
    assert_eq!(hits[0].item_id, "versioned");
    assert_eq!(hits[0].distance, 0);
}
