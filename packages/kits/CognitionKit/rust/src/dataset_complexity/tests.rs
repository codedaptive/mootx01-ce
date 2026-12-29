// codechi:test zut
use super::*;

// DSC-1 (Rust): single-value column has zero entropy.
#[test]
fn single_value_column_has_zero_entropy() {
    let col: Vec<Option<&str>> = vec![Some("A"), Some("A"), Some("A"), Some("A")];
    let out = run_dataset_column_entropy(&col, None);
    assert_eq!(out.result.entropy_a, 0.0);
    assert_eq!(out.non_null_count, 4);
    assert_eq!(out.null_count, 0);
}

// DSC-2 (Rust): uniform two-value column has entropy 1.0 bit.
#[test]
fn uniform_two_value_column_has_entropy_one_bit() {
    let col: Vec<Option<&str>> = vec![Some("A"), Some("A"), Some("B"), Some("B")];
    let out = run_dataset_column_entropy(&col, None);
    assert_eq!(out.result.entropy_a, 1.0);
    assert_eq!(out.non_null_count, 4);
    assert_eq!(out.null_count, 0);
}

// DSC-3 (Rust): null values excluded; null_count correct.
#[test]
fn null_values_excluded_from_entropy() {
    let col: Vec<Option<&str>> = vec![
        Some("A"), None, Some("A"), Some("A"), Some("A"), Some("A"),
        Some("B"), Some("B"), Some("B"), Some("C"),
    ];
    let out = run_dataset_column_entropy(&col, None);
    assert_eq!(out.non_null_count, 9);
    assert_eq!(out.null_count, 1);
    assert!(out.result.entropy_a > 0.0, "non-uniform distribution must have entropy > 0");
}

// DSC-4 (Rust): all-null column yields entropy 0.0 (B-8).
#[test]
fn all_null_column_yields_zero_entropy() {
    let col: Vec<Option<&str>> = vec![None, None, None];
    let out = run_dataset_column_entropy(&col, None);
    assert_eq!(out.result.entropy_a, 0.0);
    assert_eq!(out.non_null_count, 0);
    assert_eq!(out.null_count, 3);
}

// DSC-5 (Rust): empty column yields entropy 0.0 (B-8).
#[test]
fn empty_column_yields_zero_entropy() {
    let out = run_dataset_column_entropy(&[], None);
    assert_eq!(out.result.entropy_a, 0.0);
    assert_eq!(out.non_null_count, 0);
}

// DSC-6 (Rust): mutual information present when column_b supplied.
#[test]
fn mutual_information_present_with_two_columns() {
    let col_a: Vec<Option<&str>> = vec![Some("X"), Some("X"), Some("Y"), Some("Y")];
    let col_b: Vec<Option<&str>> = vec![Some("1"), Some("1"), Some("2"), Some("2")];
    let out = run_dataset_column_entropy(&col_a, Some(&col_b));
    assert!(out.result.entropy_b.is_some(), "entropy_b must be present for column_b");
    assert!(out.result.mutual_information.is_some(), "MI must be present for column_b");
    if let Some(mi) = out.result.mutual_information {
        assert!(mi > 0.0, "MI must be positive for perfectly correlated columns");
    }
}

// DSC-7 (Rust): jointly-null rows excluded from MI.
#[test]
fn jointly_null_rows_excluded_from_mi() {
    let col_a: Vec<Option<&str>> = vec![Some("X"), None, Some("Y"), Some("Y")];
    let col_b: Vec<Option<&str>> = vec![Some("1"), Some("1"), Some("2"), Some("2")];
    let out = run_dataset_column_entropy(&col_a, Some(&col_b));
    assert_eq!(out.non_null_count, 3);
    assert_eq!(out.null_count, 1);
}

// DSC-8 (Rust): determinism — same input twice yields same output.
#[test]
fn deterministic_output_for_same_input() {
    let col: Vec<Option<&str>> = vec![
        Some("A"), Some("A"), Some("B"), Some("C"), Some("B"), Some("A"), None,
    ];
    let out1 = run_dataset_column_entropy(&col, None);
    let out2 = run_dataset_column_entropy(&col, None);
    assert_eq!(out1.result.entropy_a, out2.result.entropy_a);
    assert_eq!(out1.non_null_count, out2.non_null_count);
}

// DSC-9 (Rust): fixture conformance — entropy ≈ 1.295 bits for the
// 3-class distribution in dataset_vectors.json (A×6, B×3, C×1 per 10 rows).
// Derivation: H = -0.6*log2(0.6) - 0.3*log2(0.3) - 0.1*log2(0.1) ≈ 1.2955 bits.
// NeuronKit.complexity uses f32 counts; tolerance 2e-3.
#[test]
fn fixture_entropy_matches_hand_derived_three_class() {
    let col: Vec<Option<&str>> = vec![
        Some("A"), Some("A"), Some("A"), Some("A"), Some("A"), Some("A"),
        Some("B"), Some("B"), Some("B"),
        Some("C"),
    ];
    let out = run_dataset_column_entropy(&col, None);
    assert!(out.result.entropy_a > 0.0);
    assert_eq!(out.non_null_count, 10);
    // H(0.6, 0.3, 0.1) ≈ 1.2955 bits. Tolerance 2e-3 (f32 arithmetic).
    let expected: f32 = 1.2955;
    assert!(
        (out.result.entropy_a - expected).abs() < 2e-3,
        "entropy {} should be near {} bits",
        out.result.entropy_a,
        expected
    );
}
