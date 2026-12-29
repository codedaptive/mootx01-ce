// codechi:test zit
// delta_numerical_swift_parity.rs
//
// Swift-parity twin for DeltaFeatureExtractor::analyze_numerical.
//
// The Swift port asserts the same four vectors through analyzeNumerical
// (Tests/SubstrateMLTests/DeltaFeatureExtractorTests.swift). Both ports must
// classify each vector identically, and `slope` is Some only for MONOTONE.
// SPEC 5.24.2 is the reference both ports must match. Both ports test
// OSCILLATING the same way: signs strictly alternate across every step, for any
// M >= 3, and a zero difference breaks the alternation.
//
// Inputs, decay_lambda, and expected results are the parity contract. They
// MUST NOT be changed to make a test pass. If a value does not match, fix the
// algorithm, not the vector.
//
// Timestamps are 0.0, 1.0, 2.0, ... epoch seconds. Classification reads only
// the values, so the timestamps exist to satisfy the (value, timestamp) shape.

use substrate_ml::delta_feature_extractor::{DeltaFeatureExtractor, DeltaType};

// NUM default decay rate (§2). Fixed by the parity contract.
const DECAY_LAMBDA: f32 = 0.8;

/// Builds (value, timestamp) pairs with timestamps 0.0, 1.0, 2.0, ...
fn series(values: &[f64]) -> Vec<(f64, f64)> {
    values
        .iter()
        .enumerate()
        .map(|(i, &v)| (v, i as f64))
        .collect()
}

// Vector: [5,5,5]. Every consecutive difference is zero, so STATIC.
// Slope is None because only MONOTONE carries a slope.
#[test]
fn swift_parity_numerical_static_has_no_slope() {
    let result = DeltaFeatureExtractor::analyze_numerical(&series(&[5.0, 5.0, 5.0]), DECAY_LAMBDA);
    assert_eq!(result.delta_type, DeltaType::Static,
        "[5,5,5] must classify as STATIC, got {:?}", result.delta_type);
    assert_eq!(result.slope, None,
        "slope must be None for STATIC, got {:?}", result.slope);
}

// Vector: [1,3,1,3,1]. Diffs [+2,-2,+2,-2] strictly alternate in sign across
// every step: OSCILLATING.
#[test]
fn swift_parity_numerical_oscillating_has_no_slope() {
    let result = DeltaFeatureExtractor::analyze_numerical(&series(&[1.0, 3.0, 1.0, 3.0, 1.0]), DECAY_LAMBDA);
    assert_eq!(result.delta_type, DeltaType::Oscillating,
        "[1,3,1,3,1] must classify as OSCILLATING, got {:?}", result.delta_type);
    assert_eq!(result.slope, None,
        "slope must be None for OSCILLATING, got {:?}", result.slope);
}

// Vector: [1,2,3,0]. Diffs [+1,+1,-3] do not strictly alternate in sign (the
// first two share a sign): DIVERGENT.
#[test]
fn swift_parity_numerical_divergent_has_no_slope() {
    let result = DeltaFeatureExtractor::analyze_numerical(&series(&[1.0, 2.0, 3.0, 0.0]), DECAY_LAMBDA);
    assert_eq!(result.delta_type, DeltaType::Divergent,
        "[1,2,3,0] must classify as DIVERGENT, got {:?}", result.delta_type);
    assert_eq!(result.slope, None,
        "slope must be None for DIVERGENT, got {:?}", result.slope);
}

// Vector: [1,2,4]. Diffs [+1,+2] all positive, so MONOTONE. Slope is the mean
// of the diffs: (1 + 2) / 2 = 1.5, exactly representable in f32.
#[test]
fn swift_parity_numerical_monotone_slope_is_mean_of_diffs() {
    let result = DeltaFeatureExtractor::analyze_numerical(&series(&[1.0, 2.0, 4.0]), DECAY_LAMBDA);
    assert_eq!(result.delta_type, DeltaType::Monotone,
        "[1,2,4] must classify as MONOTONE, got {:?}", result.delta_type);
    assert_eq!(result.slope, Some(1.5_f32),
        "slope must be Some(1.5) for MONOTONE [1,2,4], got {:?}", result.slope);
}
