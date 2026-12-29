// codechi:test zit
//! A replay of a store's own float write leaves no extra graph node.

use super::*;

#[test]
fn replay_of_a_stores_own_float_write_leaves_one_live_node() {
    let (_scratch, store) = open_store(1);
    store.add_payload("seed", 0, &VectorPayload::from_f32(&vector_a()), MODEL, "1", FILED_AT).unwrap();
    store.rebuild_hnsw_index(MODEL).unwrap();
    store.find_nearest_float(&vector_a(), MODEL, 10, FloatMetric::Cosine).unwrap();
    assert_eq!(store.hnsw_resident_node_counts(MODEL), Some((1, 1)));

    store.add_payload("written", 0, &VectorPayload::from_f32(&vector_b()), MODEL, "1", FILED_AT).unwrap();
    store.publish_resident_index().unwrap();

    let (total, live) = store.hnsw_resident_node_counts(MODEL).unwrap();
    assert_eq!(live, 2); // The seed and the written item each have one live node.
    assert_eq!(total, live);
}
