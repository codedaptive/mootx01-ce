// codechi:test zit
//! The model filter, tombstones, incremental add and reproducibility.

use super::*;

// MARK: - Filter

#[test]
fn filter_by_model_id_excludes_other_models() {
    let mut idx = FloatBruteForceIndex::new();
    let v = fp(&[1.0_f32, 0.0]);
    let ka = VectorRecordKey::new("a", 0, "model-a", "1");
    let kb = VectorRecordKey::new("b", 0, "model-b", "1");
    idx.build(&[v.clone(), v.clone()], &[ka, kb]).unwrap();
    let filter = MetadataFilter {
        model_id: Some("model-a".to_string()),
        model_version: None,
    };
    let results = idx
        .search(&v, DenseMetric::COSINE, 5, Some(&filter))
        .unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].key.item_id, "a");
}

// MARK: - Tombstone

#[test]
fn tombstoned_slot_excluded_from_search() {
    let mut idx = FloatBruteForceIndex::new();
    let v = fp(&[1.0_f32, 0.0]);
    idx.build(
        &[v.clone(), fp(&[0.0, 1.0])],
        &[key("a"), key("b")],
    )
    .unwrap();
    idx.remove(&key("a")).unwrap();
    let results = idx
        .search(&v, DenseMetric::COSINE, 5, None)
        .unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].key.item_id, "b");
}

// MARK: - Incremental add

#[test]
fn add_then_search_finds_added_vector() {
    let mut idx = FloatBruteForceIndex::new();
    let v = fp(&[1.0_f32, 0.0]);
    idx.add(key("added"), v.clone()).unwrap();
    let results = idx.search(&v, DenseMetric::COSINE, 1, None).unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].key.item_id, "added");
}

// MARK: - Reproducibility

#[test]
fn cosine_search_is_reproducible() {
    // Float lane: reproducible within one build/config (arch spec §6).
    // Same inputs → same outputs on the same platform. Does NOT assert
    // cross-platform or cross-build bit-identity.
    let mut idx = FloatBruteForceIndex::new();
    idx.build(
        &[fp(&[0.6_f32, 0.8]), fp(&[0.0, 1.0]), fp(&[0.8, 0.6])],
        &[key("a"), key("b"), key("c")],
    )
    .unwrap();
    let probe = fp(&[0.707_f32, 0.707]);

    let first = idx.search(&probe, DenseMetric::COSINE, 3, None).unwrap();
    let second = idx.search(&probe, DenseMetric::COSINE, 3, None).unwrap();

    let ids_first: Vec<_>  = first.iter().map(|h| &h.key.item_id).collect();
    let ids_second: Vec<_> = second.iter().map(|h| &h.key.item_id).collect();
    assert_eq!(ids_first, ids_second);
    let raw_first: Vec<_>  = first.iter().map(|h| h.raw_distance).collect();
    let raw_second: Vec<_> = second.iter().map(|h| h.raw_distance).collect();
    assert_eq!(raw_first, raw_second);
}
