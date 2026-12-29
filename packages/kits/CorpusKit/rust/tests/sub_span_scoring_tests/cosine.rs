// codechi:test zut
use super::*;

// ── §2: cosine_similarity — inline dot-product unit tests ────────────────────

#[test]
fn cosine_identical_unit_vectors_yields_one() {
    let a: Vec<f32> = vec![1.0, 0.0, 0.0];
    let b: Vec<f32> = vec![1.0, 0.0, 0.0];
    let c = sub_span_scoring::cosine_similarity(&a, &b);
    assert!((c - 1.0).abs() < 0.0001, "identical vectors must yield cosine 1.0; got {c}");
}

#[test]
fn cosine_orthogonal_unit_vectors_yields_zero() {
    let a: Vec<f32> = vec![1.0, 0.0];
    let b: Vec<f32> = vec![0.0, 1.0];
    let c = sub_span_scoring::cosine_similarity(&a, &b);
    assert!(c.abs() < 0.0001, "orthogonal vectors must yield cosine 0.0; got {c}");
}

#[test]
fn cosine_opposite_unit_vectors_yields_negative_one() {
    let a: Vec<f32> = vec![1.0, 0.0];
    let b: Vec<f32> = vec![-1.0, 0.0];
    let c = sub_span_scoring::cosine_similarity(&a, &b);
    assert!((c + 1.0).abs() < 0.0001, "opposite vectors must yield cosine -1.0; got {c}");
}

#[test]
fn cosine_non_unit_same_direction_yields_one() {
    let a: Vec<f32> = vec![2.0, 0.0];
    let b: Vec<f32> = vec![5.0, 0.0];
    let c = sub_span_scoring::cosine_similarity(&a, &b);
    assert!((c - 1.0).abs() < 0.0001, "scaled same-direction vectors must yield cosine 1.0; got {c}");
}

#[test]
fn cosine_zero_vector_yields_safe_zero() {
    let a: Vec<f32> = vec![1.0, 0.0];
    let z: Vec<f32> = vec![0.0, 0.0];
    let c = sub_span_scoring::cosine_similarity(&a, &z);
    assert_eq!(c, 0.0, "zero-norm vector must yield cosine 0.0 (safe fallback); got {c}");
}

#[test]
fn cosine_empty_vectors_yield_zero() {
    let c = sub_span_scoring::cosine_similarity(&[], &[]);
    assert_eq!(c, 0.0, "empty vectors must yield cosine 0.0; got {c}");
}

#[test]
fn cosine_mismatched_length_yields_zero() {
    let a: Vec<f32> = vec![1.0, 0.0];
    let b: Vec<f32> = vec![1.0, 0.0, 0.0];
    let c = sub_span_scoring::cosine_similarity(&a, &b);
    assert_eq!(c, 0.0, "mismatched-length vectors must yield cosine 0.0; got {c}");
}
