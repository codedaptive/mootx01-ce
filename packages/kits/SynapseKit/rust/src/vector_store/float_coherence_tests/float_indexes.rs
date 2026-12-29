// codechi:test rit
//! Float-coherence tests: batch and replacement keep the float indexes coherent.

use super::*;

/// A float batch keeps both the written and untouched models' float indexes.
#[test]
fn batch_keeps_touched_and_untouched_models_float_indexes() {
    let (_scratch, store) = open_store(ResidencyHint::RamResident);
    add(&store, "a", &[1.0, 0.0], "m1", "1");
    add(&store, "b", &[0.0, 1.0], "m2", "1");
    store.find_nearest_float(&[1.0, 0.0], "m1", 1, FloatMetric::Cosine).unwrap();
    store.find_nearest_float(&[1.0, 0.0], "m2", 1, FloatMetric::Cosine).unwrap();
    assert!(store.float_index_resident("m1") && store.float_index_resident("m2"));

    store.add_payloads(&[VectorPayloadInput {
        item_id: "c".into(), vector_index: 0, payload: VectorPayload::from_f32(&[1.0, 1.0]),
        model_id: "m1".into(), model_version: "1".into(), filed_at_ms: FILED_AT,
    }]).unwrap();

    assert!(store.float_index_resident("m1"), "the written model's index stays resident");
    assert!(store.float_index_resident("m2"), "a model the batch did not write keeps its index");
    let hits = store.find_nearest_float(&[1.0, 1.0], "m1", 2, FloatMetric::Cosine).unwrap();
    assert_eq!(ids(&hits), ["c", "a"]);
}

/// Replacing a float row keeps one live slot per position and does not grow
/// the live count.
#[test]
fn replacement_keeps_one_slot_and_count() {
    let (_scratch, store) = open_store(ResidencyHint::RamResident);
    add(&store, "a", &[1.0, 0.0], "m", "1");
    add(&store, "b", &[0.0, 1.0], "m", "1");
    store.find_nearest_float(&[1.0, 0.0], "m", 1, FloatMetric::Cosine).unwrap();
    let live = |store: &VectorStore| store.state.lock().unwrap().live_float_counts.get("m").copied();
    assert_eq!(live(&store), Some(2));

    // Three replacements of position (a, 0, m): twice at the same key, once
    // under a new model version, which the table also treats as the same row.
    add(&store, "a", &[0.5, 0.5], "m", "1");
    add(&store, "a", &[1.0, 1.0], "m", "1");
    add(&store, "a", &[1.0, 0.9], "m", "2");
    // A genuinely new position counts.
    add(&store, "c", &[0.0, -1.0], "m", "1");

    assert_eq!(live(&store), Some(3));
    let mut found = ids(&store.find_nearest_float(&[1.0, 0.0], "m", 10, FloatMetric::Cosine).unwrap());
    found.sort();
    assert_eq!(found, ["a", "b", "c"], "one hit per stored row");
}
