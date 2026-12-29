// codechi:test zit
//! Build, and the cosine, L2 and dot metrics.

use super::*;

// MARK: - Build

#[test]
fn build_empty_array_returns_empty_search() {
    let mut idx = FloatBruteForceIndex::new();
    idx.build(&[], &[]).unwrap();
    let probe = fp(&[1.0, 0.0]);
    let results = idx
        .search(&probe, DenseMetric::COSINE, 5, None)
        .unwrap();
    assert!(results.is_empty());
}

#[test]
fn search_before_build_returns_empty() {
    let idx = FloatBruteForceIndex::new();
    let probe = fp(&[1.0, 0.0]);
    let results = idx.search(&probe, DenseMetric::COSINE, 5, None).unwrap();
    assert!(results.is_empty());
}

// MARK: - Cosine

#[test]
fn cosine_identical_vectors_distance_near_zero() {
    let mut idx = FloatBruteForceIndex::new();
    let v = vec![0.6_f32, 0.8];
    idx.build(&[fp(&v)], &[key("a")]).unwrap();
    let results = idx.search(&fp(&v), DenseMetric::COSINE, 1, None).unwrap();
    assert_eq!(results.len(), 1);
    let dist = results[0].float_distance().unwrap();
    assert!(dist.abs() < 1e-3, "expected ~0 cosine distance, got {}", dist);
}

#[test]
fn cosine_orthogonal_vectors_distance_near_one() {
    let mut idx = FloatBruteForceIndex::new();
    idx.build(
        &[fp(&[1.0_f32, 0.0]), fp(&[0.0, 1.0])],
        &[key("a"), key("b")],
    )
    .unwrap();
    let results = idx
        .search(&fp(&[1.0, 0.0]), DenseMetric::COSINE, 2, None)
        .unwrap();
    assert_eq!(results.len(), 2);
    assert_eq!(results[0].key.item_id, "a");
    let dist_a = results[0].float_distance().unwrap();
    let dist_b = results[1].float_distance().unwrap();
    assert!(dist_a.abs() < 1e-3, "a distance should be ~0, got {}", dist_a);
    assert!((dist_b - 1.0).abs() < 1e-3, "b distance should be ~1, got {}", dist_b);
}

#[test]
fn cosine_zero_vector_fallback_distance_one() {
    let mut idx = FloatBruteForceIndex::new();
    idx.build(&[fp(&[0.0_f32, 0.0, 0.0])], &[key("zero")]).unwrap();
    let results = idx
        .search(&fp(&[1.0, 0.0, 0.0]), DenseMetric::COSINE, 1, None)
        .unwrap();
    assert_eq!(results.len(), 1);
    let dist = results[0].float_distance().unwrap();
    assert!((dist - 1.0).abs() < 1e-3, "zero-vector fallback should be 1.0, got {}", dist);
}

// MARK: - L2

#[test]
fn l2_identical_distance_zero() {
    let mut idx = FloatBruteForceIndex::new();
    let v = vec![3.0_f32, 4.0];
    idx.build(&[fp(&v)], &[key("a")]).unwrap();
    let results = idx.search(&fp(&v), DenseMetric::L2, 1, None).unwrap();
    let dist = results[0].float_distance().unwrap();
    assert!(dist.abs() < 1e-3, "identical L2 distance should be 0, got {}", dist);
}

#[test]
fn l2_pythagorean_triple() {
    let mut idx = FloatBruteForceIndex::new();
    idx.build(&[fp(&[0.0_f32, 0.0])], &[key("origin")]).unwrap();
    let results = idx
        .search(&fp(&[3.0, 4.0]), DenseMetric::L2, 1, None)
        .unwrap();
    let dist = results[0].float_distance().unwrap();
    assert!((dist - 5.0).abs() < 0.01, "expected distance 5, got {}", dist);
}

#[test]
fn l2_nearest_of_three() {
    let mut idx = FloatBruteForceIndex::new();
    idx.build(
        &[fp(&[10.0_f32, 0.0]), fp(&[3.0, 0.0]), fp(&[1.0, 0.0])],
        &[key("far"), key("medium"), key("near")],
    )
    .unwrap();
    let results = idx
        .search(&fp(&[0.0, 0.0]), DenseMetric::L2, 3, None)
        .unwrap();
    assert_eq!(results[0].key.item_id, "near");
    assert_eq!(results[1].key.item_id, "medium");
    assert_eq!(results[2].key.item_id, "far");
}

// MARK: - Dot

#[test]
fn dot_higher_product_ranks_first() {
    let mut idx = FloatBruteForceIndex::new();
    idx.build(
        &[fp(&[0.1_f32, 0.0]), fp(&[1.0, 0.0])],
        &[key("weak"), key("strong")],
    )
    .unwrap();
    let results = idx
        .search(&fp(&[1.0, 0.0]), DenseMetric::DOT, 2, None)
        .unwrap();
    // "strong" has higher dot → lower negated distance → ranks first
    assert_eq!(results[0].key.item_id, "strong");
    assert_eq!(results[1].key.item_id, "weak");
}
