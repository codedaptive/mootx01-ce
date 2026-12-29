// codechi:test rit
//! Float vectors round-trip and rank by cosine, model-scoped, rebuild over the same
//! storage, and match the cross-language rank fixture.

use super::*;

// ── Round-trip + exactness ──────────────────────────────────────────────────

#[test]
fn float_round_trips_through_store_and_ranks_by_cosine() {
    let store = fresh_store();
    add_float(&store, "near", &[1.0, 0.0, 0.0], "m");
    add_float(&store, "far", &[0.0, 1.0, 0.0], "m");

    let matches = store
        .find_nearest_float(&[1.0, 0.0, 0.0], "m", 2, FloatMetric::Cosine)
        .expect("find_nearest_float");
    assert_eq!(matches.len(), 2);
    assert_eq!(matches[0].item_id, "near");
    assert_eq!(matches[1].item_id, "far");
    // Exactness: nearest is an exact direction match → distance 0; orthogonal
    // → cosine distance 1.0 → ×10_000 = 10000.
    assert_eq!(matches[0].distance, 0);
    assert_eq!(matches[1].distance, 10_000);
}

#[test]
fn find_nearest_float_exactness_hand_computed() {
    let store = fresh_store();
    // Probe [3,4,0], ‖probe‖=5.
    //   a=[3,4,0] identical → cos 1.000 → dist 0
    //   b=[4,3,0] cos 24/25=0.96 → dist 0.04 → ×1e4 = 400
    //   c=[0,0,1] orthogonal → cos 0 → dist 1.0 → 10000
    add_float(&store, "a", &[3.0, 4.0, 0.0], "m");
    add_float(&store, "b", &[4.0, 3.0, 0.0], "m");
    add_float(&store, "c", &[0.0, 0.0, 1.0], "m");

    let matches = store
        .find_nearest_float(&[3.0, 4.0, 0.0], "m", 3, FloatMetric::Cosine)
        .expect("find_nearest_float");
    let ids: Vec<&str> = matches.iter().map(|m| m.item_id.as_str()).collect();
    assert_eq!(ids, vec!["a", "b", "c"]);
    assert_eq!(matches[0].distance, 0);
    assert_eq!(matches[1].distance, 400);
    assert_eq!(matches[2].distance, 10_000);
}

#[test]
fn find_nearest_float_is_model_scoped() {
    let store = fresh_store();
    add_float(&store, "in", &[1.0, 0.0], "model-a");
    add_float(&store, "out", &[1.0, 0.0], "model-b"); // same vector, other model
    let matches = store
        .find_nearest_float(&[1.0, 0.0], "model-a", 5, FloatMetric::Cosine)
        .expect("find_nearest_float");
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].item_id, "in");
}

// ── Reload after reopen ─────────────────────────────────────────────────────

#[test]
fn float_index_rebuilds_on_fresh_store_over_same_storage() {
    // Share one Storage across two VectorStores: the second is a
    // "process restart" — it has no resident float state and must rebuild
    // the float index from the `vectors` table on first find_nearest_float.
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    {
        let store1 = VectorStore::open(storage.clone()).expect("open 1");
        add_float(&store1, "near", &[1.0, 0.0, 0.0], "m");
        add_float(&store1, "far", &[0.0, 0.0, 1.0], "m");
    }
    // store2 starts with float_index_built = false → lazy rebuild from table.
    let store2 = VectorStore::new(storage, None);
    let matches = store2
        .find_nearest_float(&[1.0, 0.0, 0.0], "m", 2, FloatMetric::Cosine)
        .expect("find_nearest_float after reopen");
    assert_eq!(matches.len(), 2);
    assert_eq!(matches[0].item_id, "near");
    assert_eq!(matches[1].item_id, "far");
}

// ── Cross-language rank fixture (Rust half) ─────────────────────────────────

#[test]
fn rank_fixture_rust_order() {
    let store = fresh_store();
    for (id, v) in rank_vectors() {
        add_float(&store, id, &v, RANK_MODEL);
    }
    let matches = store
        .find_nearest_float(&RANK_PROBE, RANK_MODEL, 5, FloatMetric::Cosine)
        .expect("find_nearest_float");
    let ids: Vec<&str> = matches.iter().map(|m| m.item_id.as_str()).collect();
    assert_eq!(ids, RANK_EXPECTED_ORDER.to_vec());
}

#[test]
fn farthest_rank_fixture_rust_order() {
    // find_farthest_float surfaces the most DISSIMILAR rows first — the exact
    // reverse of the nearest fixture (no ties). Both languages MUST agree.
    let store = fresh_store();
    for (id, v) in rank_vectors() {
        add_float(&store, id, &v, RANK_MODEL);
    }
    let matches = store
        .find_farthest_float(&RANK_PROBE, RANK_MODEL, 5, FloatMetric::Cosine)
        .expect("find_farthest_float");
    let ids: Vec<&str> = matches.iter().map(|m| m.item_id.as_str()).collect();
    assert_eq!(ids, RANK_EXPECTED_FARTHEST_ORDER.to_vec());
}
