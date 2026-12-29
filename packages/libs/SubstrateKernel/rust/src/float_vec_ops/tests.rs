// codechi:test zit
// float_vec_ops/tests.rs: unit tests of the scalar float-vector ops.

use super::*;

// Helper: check if two f32 values are within tolerance.
fn approx_eq(a: f32, b: f32, tol: f32) -> bool {
    (a - b).abs() < tol
}

// ----- l2_norm -----

#[test]
fn l2_norm_of_zero_vector_is_zero() {
    let v = vec![0.0f32; 8];
    assert_eq!(l2_norm(&v), 0.0);
}

#[test]
fn l2_norm_of_empty_is_zero() {
    assert_eq!(l2_norm(&[]), 0.0);
}

#[test]
fn l2_norm_of_unit_basis_vector_is_one() {
    // [1, 0, 0, 0] → norm = 1.0
    let v = vec![1.0f32, 0.0, 0.0, 0.0];
    assert!(approx_eq(l2_norm(&v), 1.0, 1e-7));
}

#[test]
fn l2_norm_known_value() {
    // [3, 4] → norm = 5
    let v = vec![3.0f32, 4.0f32];
    assert!(approx_eq(l2_norm(&v), 5.0, 1e-6));
}

// ----- l2_normalize -----

#[test]
fn l2_normalize_zero_vector_returns_unchanged() {
    // Zero-vector passthrough: the contract guarantees no panic and
    // a zero-vector output (which projects to Fingerprint256::ZERO
    // through float_simhash_project, the no-information signal).
    let v = vec![0.0f32; 4];
    let out = l2_normalize(v.clone());
    assert_eq!(out, v, "zero vector must be returned unchanged");
}

#[test]
fn l2_normalize_produces_unit_vector() {
    let v = vec![3.0f32, 4.0f32, 0.0f32];
    let normed = l2_normalize(v);
    let norm_sq: f32 = normed.iter().map(|&x| x * x).sum();
    assert!(approx_eq(norm_sq.sqrt(), 1.0, 1e-6),
            "normalised vector must have unit norm; got norm={}", norm_sq.sqrt());
}

#[test]
fn l2_normalize_already_unit_vector_unchanged() {
    // A vector that is already unit should stay unit after normalisation.
    let v = vec![1.0f32, 0.0, 0.0];
    let out = l2_normalize(v.clone());
    let norm: f32 = out.iter().map(|&x| x * x).sum::<f32>().sqrt();
    assert!(approx_eq(norm, 1.0, 1e-6));
}

#[test]
fn l2_normalize_bit_pattern_matches_operation_order() {
    // Canonical test: verify the exact bit pattern for a known input.
    // Input: [1.0, 0.0, 0.0] — norm_sq = 1.0, inv_norm = 1.0/1.0 = 1.0.
    let v = vec![1.0f32, 0.0, 0.0];
    let out = l2_normalize(v);
    // inv_norm = 1.0 / sqrt(1.0) = 1.0; each element unchanged.
    assert_eq!(out[0].to_bits(), 1.0f32.to_bits());
    assert_eq!(out[1].to_bits(), 0.0f32.to_bits());
    assert_eq!(out[2].to_bits(), 0.0f32.to_bits());
}

#[test]
fn l2_normalize_three_four_five_canonical() {
    // [3, 4] normalises to [0.6, 0.8]. Neither value is exact in binary
    // floating point, so the assertions below use a 1e-7 tolerance.
    let v = vec![3.0f32, 4.0f32];
    let out = l2_normalize(v);
    // norm_sq = 9 + 16 = 25; sqrt(25) = 5.0; inv_norm = 1.0/5.0 ≈ 0.2
    // out[0] = 3.0 * 0.2 ≈ 0.6, out[1] = 4.0 * 0.2 ≈ 0.8
    assert!(approx_eq(out[0], 0.6, 1e-7), "expected 0.6 got {}", out[0]);
    assert!(approx_eq(out[1], 0.8, 1e-7), "expected 0.8 got {}", out[1]);
}

// ----- dot -----

#[test]
fn dot_of_unit_basis_vectors_is_zero() {
    let a = vec![1.0f32, 0.0, 0.0];
    let b = vec![0.0f32, 1.0, 0.0];
    assert_eq!(dot(&a, &b), 0.0);
}

#[test]
fn dot_of_identical_unit_vector_is_one() {
    let a = vec![1.0f32, 0.0, 0.0];
    assert!(approx_eq(dot(&a, &a), 1.0, 1e-7));
}

#[test]
fn dot_known_value() {
    let a = vec![1.0f32, 2.0, 3.0];
    let b = vec![4.0f32, 5.0, 6.0];
    // 1*4 + 2*5 + 3*6 = 4 + 10 + 18 = 32
    assert!(approx_eq(dot(&a, &b), 32.0, 1e-6));
}

// ----- cosine -----

#[test]
fn cosine_of_identical_unit_vectors_is_one() {
    let v = vec![1.0f32, 0.0, 0.0];
    assert!(approx_eq(cosine(&v, &v), 1.0, 1e-7));
}

#[test]
fn cosine_of_orthogonal_unit_vectors_is_zero() {
    let a = vec![1.0f32, 0.0];
    let b = vec![0.0f32, 1.0];
    assert_eq!(cosine(&a, &b), 0.0);
}

#[test]
fn cosine_of_opposite_unit_vectors_is_neg_one() {
    let a = vec![1.0f32, 0.0];
    let b = vec![-1.0f32, 0.0];
    assert!(approx_eq(cosine(&a, &b), -1.0, 1e-7));
}

#[test]
fn cosine_on_normalised_inputs_equals_dot() {
    let raw_a = vec![3.0f32, 4.0, 0.0];
    let raw_b = vec![0.0f32, 4.0, 3.0];
    let a = l2_normalize(raw_a);
    let b = l2_normalize(raw_b);
    let c = cosine(&a, &b);
    let d = dot(&a, &b);
    assert!(approx_eq(c, d, 1e-7),
            "cosine and dot must agree for normalised inputs: cosine={c} dot={d}");
}

// Dimension mismatch must panic in release builds too.

#[test]
#[should_panic(expected = "dimension mismatch")]
fn dot_panics_on_dimension_mismatch() {
    let a = vec![1.0f32, 2.0];
    let b = vec![1.0f32, 2.0, 3.0];
    dot(&a, &b);
}

#[test]
#[should_panic(expected = "dimension mismatch")]
fn cosine_panics_on_dimension_mismatch() {
    let a = l2_normalize(vec![1.0f32, 0.0]);
    let b = l2_normalize(vec![1.0f32, 0.0, 0.0]);
    cosine(&a, &b);
}
