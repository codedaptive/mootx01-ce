// codechi:test zit
//! Farthest (anti-similarity) search.

use super::*;

// MARK: - Farthest (anti-similarity)

#[test]
fn farthest_returns_most_dissimilar_first() {
    let mut idx = FloatBruteForceIndex::new();
    idx.build(
        &[fp(&[1.0_f32, 0.0]), fp(&[1.0, 1.0]), fp(&[-1.0, 0.0])],
        &[key("a"), key("b"), key("c")],
    )
    .unwrap();
    let results = idx
        .search_farthest(&fp(&[1.0, 0.0]), DenseMetric::COSINE, 3, None)
        .unwrap();
    assert_eq!(results.len(), 3);
    assert_eq!(results[0].key.item_id, "c"); // most dissimilar first
    assert_eq!(results[1].key.item_id, "b");
    assert_eq!(results[2].key.item_id, "a"); // most similar last
}

#[test]
fn farthest_is_reverse_of_nearest_on_distinct_distances() {
    let mut idx = FloatBruteForceIndex::new();
    idx.build(
        &[fp(&[1.0_f32, 0.0]), fp(&[1.0, 1.0]), fp(&[-1.0, 0.0])],
        &[key("near"), key("mid"), key("far")],
    )
    .unwrap();
    let probe = fp(&[1.0, 0.0]);
    let nearest = idx.search(&probe, DenseMetric::COSINE, 3, None).unwrap();
    let farthest = idx
        .search_farthest(&probe, DenseMetric::COSINE, 3, None)
        .unwrap();
    let n: Vec<&str> = nearest.iter().map(|h| h.key.item_id.as_str()).collect();
    let f: Vec<&str> = farthest.iter().map(|h| h.key.item_id.as_str()).collect();
    assert_eq!(n, vec!["near", "mid", "far"]);
    assert_eq!(f, vec!["far", "mid", "near"]);
}

#[test]
fn farthest_tie_break_by_item_id_ascending() {
    let mut idx = FloatBruteForceIndex::new();
    let v = vec![1.0_f32, 0.0];
    // Three identical vectors → identical distance and vec_hash; the tie
    // falls to the key, so item_id ASCENDING in BOTH directions (the
    // determinism contract).
    idx.build(
        &[fp(&v), fp(&v), fp(&v)],
        &[key("zzz"), key("aaa"), key("mmm")],
    )
    .unwrap();
    let results = idx
        .search_farthest(&fp(&v), DenseMetric::COSINE, 3, None)
        .unwrap();
    let ids: Vec<&str> = results.iter().map(|h| h.key.item_id.as_str()).collect();
    assert_eq!(ids, vec!["aaa", "mmm", "zzz"]);
}

#[test]
fn farthest_respects_filter() {
    let mut idx = FloatBruteForceIndex::new();
    let ka = VectorRecordKey::new("a", 0, "model-a", "1");
    let kb = VectorRecordKey::new("b", 0, "model-a", "1");
    let kz = VectorRecordKey::new("z", 0, "model-b", "1");
    idx.build(
        &[fp(&[1.0_f32, 0.0]), fp(&[-1.0, 0.0]), fp(&[-1.0, 0.0])],
        &[ka, kb, kz],
    )
    .unwrap();
    let filter = MetadataFilter {
        model_id: Some("model-a".to_string()),
        model_version: None,
    };
    let results = idx
        .search_farthest(&fp(&[1.0, 0.0]), DenseMetric::COSINE, 1, Some(&filter))
        .unwrap();
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].key.item_id, "b"); // dissimilar model-a row
}

#[test]
fn farthest_rejects_binary_metric() {
    let mut idx = FloatBruteForceIndex::new();
    idx.build(&[fp(&[1.0_f32, 0.0])], &[key("a")]).unwrap();
    assert!(idx
        .search_farthest(&fp(&[1.0, 0.0]), DenseMetric::HAMMING, 1, None)
        .is_err());
}

#[test]
fn k_larger_than_corpus_returns_all() {
    let mut idx = FloatBruteForceIndex::new();
    idx.build(
        &[fp(&[1.0_f32, 0.0]), fp(&[0.0, 1.0])],
        &[key("a"), key("b")],
    )
    .unwrap();
    let results = idx
        .search(&fp(&[1.0, 0.0]), DenseMetric::COSINE, 100, None)
        .unwrap();
    assert_eq!(results.len(), 2);
}
