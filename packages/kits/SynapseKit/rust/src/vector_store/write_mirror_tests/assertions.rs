//! Shared assertion and write helpers of the write-mirror tests.

use super::*;

pub(super) fn ids(hits: &[VectorMatch]) -> Vec<String> {
    hits.iter().map(|h| h.item_id.clone()).collect()
}

pub(super) fn hits_with_distance(hits: &[VectorMatch]) -> Vec<(String, i32)> {
    hits.iter().map(|h| (h.item_id.clone(), h.distance)).collect()
}

/// Write A at the key with the `Committed` seam armed to write B there: A
/// commits, B commits and runs its mirror, then A's mirror runs. Both writes
/// have returned when this does.
pub(super) fn write_interleaved(store: &VectorStore) {
    store.arm_write_mirror_interleave(WriteMirrorSite::Committed, |s| {
        s.add_payload(KEY, 0, &VectorPayload::from_f32(&vector_b()), MODEL, "1", FILED_AT)
            .expect("interleaved write B");
    });
    store.add_payload(KEY, 0, &VectorPayload::from_f32(&vector_a()), MODEL, "1", FILED_AT)
        .expect("write A");
}

/// The table holds B at the key, and under `metric` the float lane serves B
/// at the key and nothing of A there.
pub(super) fn assert_serves_b(store: &VectorStore, metric: FloatMetric, context: &str) {
    let stored = store.get_payload(KEY, 0, MODEL).expect("read the key");
    assert_eq!(stored.map(|p| p.bytes), Some(VectorPayload::from_f32(&vector_b()).bytes),
        "{context}: the table must hold B, the last commit");
    let own = store.find_nearest_float(&vector_b(), MODEL, 5, metric).expect("query B");
    assert!(own.first().is_some_and(|h| h.item_id == KEY && h.distance == 0),
        "{context}: B must be served at the key; got {:?}", hits_with_distance(&own));
    let stale = store.find_nearest_float(&vector_a(), MODEL, COUNT, metric).expect("query A");
    assert!(!stale.iter().any(|h| h.item_id == KEY && h.distance == 0),
        "{context}: A, the overwritten write, must not be served at the key; got {:?}", hits_with_distance(&stale));
}

/// The query answered from the HNSW graph at the serving generation.
pub(super) fn assert_served_from_graph(store: &VectorStore, context: &str) {
    let serving_gen = store.serving_generation(MODEL).expect("serving generation");
    assert!(store.hnsw_index_resident(MODEL),
        "{context}: the query must run on the HNSW path, a graph resident");
    assert_eq!(store.last_served_graph_generation(MODEL), Some(serving_gen),
        "{context}: the resident graph must carry the serving generation it answered with");
}

/// The serving model's live float count, as the store holds it.
pub(super) fn live_float_count(store: &VectorStore) -> Option<u32> {
    store.state.lock().expect("state lock").live_float_counts.get(MODEL).copied()
}

// ── Gate 3: a change of kind retires the old kind ────────────────

/// The float the key held before a binary write replaced it is not served
/// under cosine or L2, and the write moved the model's membership epoch.
/// Above the HNSW threshold cosine takes the graph and L2 the exact index;
/// below it both take the exact index.
pub(super) fn assert_float_retired(store: &VectorStore, old: &[f32], stamp: HnswMembershipStamp, context: &str) {
    assert_ne!(store.hnsw_membership_stamp_now(MODEL).expect("stamp"), stamp,
        "{context}: the change of kind must move the membership epoch");
    for metric in [FloatMetric::Cosine, FloatMetric::L2] {
        let hits = store.find_nearest_float(old, MODEL, COUNT, metric).expect("float query");
        assert!(!hits.is_empty(), "{context}: the live float rows must still answer");
        assert!(!hits.iter().any(|h| h.item_id == KEY),
            "{context}: the float the binary write replaced must not be served ({metric:?}); got {:?}", ids(&hits));
    }
}

/// The engram the key held before a float write replaced it is not served by
/// the binary index, and the write moved the membership epoch.
pub(super) fn assert_binary_retired(store: &VectorStore, stamp: HnswMembershipStamp, context: &str) {
    assert_ne!(store.hnsw_membership_stamp_now(MODEL).expect("stamp"), stamp,
        "{context}: the change of kind must move the membership epoch");
    let hits = store.find_nearest(&engram(3), MODEL, BINARY_COUNT).expect("binary query");
    assert!(!hits.is_empty(), "{context}: the live binary rows must still answer");
    assert!(!hits.iter().any(|h| h.item_id == KEY),
        "{context}: the engram the float write replaced must not be served; got {:?}", ids(&hits));
}

pub(super) fn input(payload: VectorPayload) -> VectorPayloadInput {
    VectorPayloadInput {
        item_id: KEY.to_string(),
        vector_index: 0,
        payload,
        model_id: MODEL.to_string(),
        model_version: "1".to_string(),
        filed_at_ms: FILED_AT,
    }
}
