// codechi:test zit
//! A single write after a swap reaches the resident graph.

use super::*;

// ── Single write after a swap reaches the resident graph ──────────────────────

/// A publish installs the rebuilt HNSW graph and builds no float index. A
/// single `add_payload` made before the model's next float query must still
/// reach that graph (SPEC § 5, graph membership follows every write): (a) a
/// new row is found by its own vector, and (b) a replaced row is found by its
/// new vector and not by its old bytes. The next query builds the float
/// index, finds the graph resident, skips the load and serves the graph, so a
/// write the graph missed is invisible.
#[test]
fn single_write_after_swap_reaches_resident_graph() {
    let (_scratch, db) = tmp_db();
    let store = open_store(&db);
    // Above the threshold so the publish builds a graph and the query routes to it.
    let count = HNSW_THRESHOLD as usize + 3;

    insert_float_vectors_prefixed(&store, count, 90, "old");
    store.begin_shadow_generation(&[MODEL_A]).expect("begin shadow");
    insert_float_vectors_prefixed(&store, count, 91, "new");
    store.publish_shadow_generation(&[MODEL_A]).expect("publish");

    // The scenario: the swap's graph is resident and no float index is built.
    assert!(store.hnsw_index_resident(MODEL_A),
        "precondition: publish_shadow_generation must leave a resident graph");
    assert!(!store.float_index_resident(MODEL_A),
        "precondition: publish_shadow_generation must build no float index");
    let builds_after_swap = store.hnsw_build_count_for(MODEL_A);

    // Mixed signs keep both written vectors apart from every corpus row and
    // from each other.
    let added = [0.5_f32, -0.5, 0.5, -0.5];
    let replacement = [-0.5_f32, 0.5, 0.5, -0.5];
    let replaced_id = "new-0";
    let old_bytes = store
        .get_payload(replaced_id, 0, MODEL_A)
        .expect("read the row to replace")
        .expect("the row to replace is present")
        .as_f32_vec()
        .expect("float32 payload");

    // (a) A new row.
    store
        .add_payload("added", 0, &VectorPayload::from_f32(&added), MODEL_A, "v1", FILED_AT + 100)
        .expect("add a new row");
    // (b) A replace of an existing row's vector.
    store
        .add_payload(replaced_id, 0, &VectorPayload::from_f32(&replacement), MODEL_A, "v1", FILED_AT + 100)
        .expect("replace a row's vector");

    // Self-probe (a): the new row is its own nearest neighbour at distance ~0.
    let added_hit = store
        .find_nearest_float(&added, MODEL_A, 1, FloatMetric::Cosine)
        .expect("probe the new row")
        .into_iter()
        .next()
        .map(|m| (m.item_id, m.distance));
    // Self-probe (b): the replaced row answers its new vector at distance ~0.
    let replaced_hit = store
        .find_nearest_float(&replacement, MODEL_A, 1, FloatMetric::Cosine)
        .expect("probe the replaced row")
        .into_iter()
        .next()
        .map(|m| (m.item_id, m.distance));
    // (b) The old bytes are not served: the replaced row is not at distance ~0
    // from its former vector.
    let old_bytes_served = store
        .find_nearest_float(&old_bytes, MODEL_A, count + 1, FloatMetric::Cosine)
        .expect("probe the old bytes")
        .iter()
        .any(|m| m.item_id == replaced_id && m.distance <= 1);

    let added_served = added_hit.as_ref().is_some_and(|(id, d)| id == "added" && *d <= 1);
    let replaced_served = replaced_hit.as_ref().is_some_and(|(id, d)| id == replaced_id && *d <= 1);
    assert!(
        added_served && replaced_served && !old_bytes_served,
        "a single write after a swap must reach the resident graph: \
         (a) new row top hit {added_hit:?}, (b) replaced row top hit {replaced_hit:?}, \
         (b) old bytes served {old_bytes_served}"
    );

    // The swap's graph answered, at the serving generation, without a rebuild.
    assert_eq!(store.last_served_graph_generation(MODEL_A), Some(1),
        "the resident graph must answer the queries at serving generation 1");
    assert_eq!(store.hnsw_build_count_for(MODEL_A), builds_after_swap,
        "the queries must be answered by the swap's graph, not a rebuilt one");
}
