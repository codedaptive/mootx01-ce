// delta_feature_extractor.rs
//
// Delta feature analysis per SUBSTRATEML_SPEC § 5.24.2.
//
// Analyzes an ordered sequence of (value, timestamp) observations for a
// single feature (REL, ENT, or NUM schema) and classifies the sequence's
// trajectory. Feeds Stage 2.5 of the distillation pipeline, rescuing
// CONVERGENT features that fail the structural threshold because no single
// value reaches df >= τ_struct.
//
// DeltaType classification (SUBSTRATEML_SPEC § 5.24.2):
//   STATIC      — all values identical; handled by Stage 2 recurrence threshold
//   CONVERGENT  — categorical sequence converges to a stable terminal value
//   MONOTONE    — numerical sequence trends monotonically (all diffs same sign)
//   OSCILLATING — categorical: period-2 pattern on the last 4 observations
//                 (A→B→A→B). Numerical: signs strictly alternate across every
//                 step for any M >= 3; a zero difference breaks the alternation.
//   DIVERGENT   — no classifiable pattern; drop
//
// Default decay lambdas (SUBSTRATEML_SPEC § 5.24.2): categorical = 0.5,
// numerical = 0.8.
//
// Timestamps are f64 Unix epoch seconds. Confidence: 1.0 for STATIC (both
// paths), C for categorical CONVERGENT, decay_lambda for numerical MONOTONE,
// 0.0 for OSCILLATING and DIVERGENT. Full temporal weighting applied upstream
// in DistillationPipeline.
//
// This root is over 150 lines only because of its inline tests.

mod decimal_layout;
mod delta_analysis;
mod delta_feature_extractor_impl;
mod delta_feature_extractor_numerical;
mod delta_type;
mod delta_type_impl;
mod display_for_delta_type;
mod split_lower_exp;
mod swift_double_description;
mod swift_shortest_digits;

pub use delta_analysis::DeltaAnalysis;
pub use delta_type::DeltaType;

#[cfg(test)]
use swift_double_description::swift_double_description;

/// Pure-function namespace for delta feature extraction.
/// No state, no I/O.
pub struct DeltaFeatureExtractor;

#[cfg(test)]
mod tests {
    use super::*;

    const T0: f64 = 0.0;
    const T1: f64 = 1.0;
    const T2: f64 = 2.0;
    const T3: f64 = 3.0;

    #[test]
    fn categorical_convergent_at_threshold() {
        let seq = [("A".to_string(), 0.0), ("A".to_string(), 86400.0), ("B".to_string(), 172800.0), ("B".to_string(), 259200.0)];
        let result = DeltaFeatureExtractor::analyze_categorical(&seq, 0.5);
        assert_eq!(result.delta_type, DeltaType::Convergent);
        assert_eq!(result.terminal_value, "B");
        assert!((result.convergence_score - 0.5).abs() < 1e-5);
    }

    #[test]
    fn categorical_below_lambda_is_divergent() {
        let seq = [("A".to_string(), 0.0), ("B".to_string(), 86400.0), ("B".to_string(), 172800.0)];
        let result = DeltaFeatureExtractor::analyze_categorical(&seq, 0.9);
        assert_eq!(result.delta_type, DeltaType::Divergent);
    }

    #[test]
    fn numerical_monotone_decreasing() {
        let seq = [(10.0, 0.0), (7.0, 86400.0), (4.0, 172800.0), (1.0, 259200.0)];
        let result = DeltaFeatureExtractor::analyze_numerical(&seq, 0.8);
        assert_eq!(result.delta_type, DeltaType::Monotone);
        assert!(result.slope.unwrap_or(0.0) < 0.0);
    }

    #[test]
    fn numerical_oscillating() {
        let seq = [(1.0, 0.0), (3.0, 86400.0), (1.0, 172800.0), (3.0, 259200.0)];
        let result = DeltaFeatureExtractor::analyze_numerical(&seq, 0.8);
        assert_eq!(result.delta_type, DeltaType::Oscillating);
    }

    #[test]
    fn categorical_empty_sequence() {
        let result = DeltaFeatureExtractor::analyze_categorical(&[], 0.5);
        assert_eq!(result.delta_type, DeltaType::Static);
        assert_eq!(result.terminal_value, "");
    }

    #[test]
    fn categorical_m_2_at_threshold_is_convergent() {
        let seq = [("A".to_string(), 0.0), ("B".to_string(), 86400.0)];
        let result = DeltaFeatureExtractor::analyze_categorical(&seq, 0.5);
        assert_eq!(result.delta_type, DeltaType::Convergent);
        assert_eq!(result.terminal_value, "B");
        assert!((result.convergence_score - 0.5).abs() < 1e-5);
    }

    #[test]
    fn categorical_never_monotone() {
        let shapes: &[&[&str]] = &[&["A", "B"], &["A", "B", "C"], &["A", "B", "C", "D"],
            &["A", "A", "B", "B"], &["A", "B", "A", "B"], &["A", "A", "A", "B"]];
        let stamps = [0.0, 86400.0, 172800.0, 259200.0];
        for values in shapes {
            let seq: Vec<_> = values.iter().zip(stamps).map(|(v, t)| (v.to_string(), t)).collect();
            let result = DeltaFeatureExtractor::analyze_categorical(&seq, 0.5);
            assert_ne!(result.delta_type, DeltaType::Monotone);
        }
    }

    #[test]
    fn categorical_m_3_alternating_shorter() {
        let seq = [("A".to_string(), 0.0), ("B".to_string(), 86400.0), ("A".to_string(), 172800.0)];
        let result = DeltaFeatureExtractor::analyze_categorical(&seq, 0.5);
        assert_eq!(result.delta_type, DeltaType::Divergent);
    }

    // --- analyze_categorical ---

    #[test]
    fn test_categorical_convergent() {
        // A, B, B → terminal=B, k=2, C=2/3≈0.667 ≥ 0.5 → CONVERGENT
        let seq = vec![
            ("A".to_string(), T0),
            ("B".to_string(), T1),
            ("B".to_string(), T2),
        ];
        let result = DeltaFeatureExtractor::analyze_categorical(&seq, 0.5);
        assert_eq!(result.delta_type, DeltaType::Convergent);
        assert!((result.convergence_score - 2.0 / 3.0).abs() < 0.001);
    }

    #[test]
    fn test_categorical_static() {
        // All same → STATIC, score=1.0
        let seq = vec![
            ("X".to_string(), T0),
            ("X".to_string(), T1),
            ("X".to_string(), T2),
        ];
        let result = DeltaFeatureExtractor::analyze_categorical(&seq, 0.5);
        assert_eq!(result.delta_type, DeltaType::Static);
        assert_eq!(result.convergence_score, 1.0);
    }

    #[test]
    fn test_categorical_oscillating() {
        // A, B, A, B → period-2 on last 4 → OSCILLATING
        let seq = vec![
            ("A".to_string(), T0),
            ("B".to_string(), T1),
            ("A".to_string(), T2),
            ("B".to_string(), T3),
        ];
        let result = DeltaFeatureExtractor::analyze_categorical(&seq, 0.5);
        assert_eq!(result.delta_type, DeltaType::Oscillating);
    }

    // --- analyze_numerical ---

    #[test]
    fn test_numerical_monotone() {
        // 1.0, 2.0, 3.0 → diffs=[1.0, 1.0], all positive → MONOTONE, slope=1.0
        let seq = vec![(1.0, T0), (2.0, T1), (3.0, T2)];
        let result = DeltaFeatureExtractor::analyze_numerical(&seq, 0.8);
        assert_eq!(result.delta_type, DeltaType::Monotone);
        let slope = result.slope.expect("slope must be Some for MONOTONE");
        assert!((slope - 1.0).abs() < 0.001);
    }

    #[test]
    fn test_length_one_categorical_is_static() {
        let seq = vec![("A".to_string(), T0)];
        let result = DeltaFeatureExtractor::analyze_categorical(&seq, 0.5);
        assert_eq!(result.delta_type, DeltaType::Static);
        assert_eq!(result.convergence_score, 1.0);
    }

    #[test]
    fn test_length_one_numerical_is_static() {
        let seq = vec![(42.0, T0)];
        let result = DeltaFeatureExtractor::analyze_numerical(&seq, 0.8);
        assert_eq!(result.delta_type, DeltaType::Static);
        assert_eq!(result.convergence_score, 1.0);
        assert!(result.slope.is_none());
    }

    // --- DeltaType string repr ---

    #[test]
    fn test_delta_type_string_repr() {
        assert_eq!(DeltaType::Static.as_str(), "STATIC");
        assert_eq!(DeltaType::Convergent.as_str(), "CONVERGENT");
        assert_eq!(DeltaType::Monotone.as_str(), "MONOTONE");
        assert_eq!(DeltaType::Oscillating.as_str(), "OSCILLATING");
        assert_eq!(DeltaType::Divergent.as_str(), "DIVERGENT");
    }

    #[test]
    fn test_delta_type_display() {
        assert_eq!(format!("{}", DeltaType::Static), "STATIC");
        assert_eq!(format!("{}", DeltaType::Convergent), "CONVERGENT");
        assert_eq!(format!("{}", DeltaType::Monotone), "MONOTONE");
        assert_eq!(format!("{}", DeltaType::Oscillating), "OSCILLATING");
        assert_eq!(format!("{}", DeltaType::Divergent), "DIVERGENT");
    }

    // --- R-113 numerical rules (SUBSTRATEML_SPEC § 5.24.2) ---

    #[test]
    fn numerical_three_point_alternation_is_oscillating() {
        // [1, 3, 1]: diffs [+2, -2] strictly alternate over M = 3, so OSCILLATING.
        let seq = vec![(1.0, T0), (3.0, T1), (1.0, T2)];
        let result = DeltaFeatureExtractor::analyze_numerical(&seq, 0.8);
        assert_eq!(result.delta_type, DeltaType::Oscillating);
        assert_eq!(result.convergence_score, 0.0);
        assert_eq!(result.confidence, 0.0);
        assert!(result.slope.is_none());
    }

    #[test]
    fn numerical_alternation_must_hold_across_every_step() {
        // [1, 2, 4, 3, 4, 3]: diffs [+1, +2, -1, +1, -1]. The first two steps share
        // a sign, so the signs do not strictly alternate and the sequence is DIVERGENT,
        // even though its last four diffs alternate.
        let seq: Vec<(f64, f64)> = [1.0, 2.0, 4.0, 3.0, 4.0, 3.0]
            .iter()
            .enumerate()
            .map(|(i, &v)| (v, i as f64))
            .collect();
        let result = DeltaFeatureExtractor::analyze_numerical(&seq, 0.8);
        assert_eq!(result.delta_type, DeltaType::Divergent);
        assert_eq!(result.convergence_score, 0.0);
        assert_eq!(result.confidence, 0.0);
        assert!(result.slope.is_none());
    }

    #[test]
    fn numerical_zero_difference_breaks_alternation() {
        // [1, 3, 3, 1]: diffs [+2, 0, -2]. The zero step has no sign, so the
        // alternation breaks and the sequence is DIVERGENT.
        let seq = vec![(1.0, T0), (3.0, T1), (3.0, T2), (1.0, T3)];
        let result = DeltaFeatureExtractor::analyze_numerical(&seq, 0.8);
        assert_eq!(result.delta_type, DeltaType::Divergent);
        assert_eq!(result.confidence, 0.0);

        // [1, 1, 3, 1, 3, 1]: diffs [0, +2, -2, +2, -2]. The leading zero sits outside
        // the last four differences, so only an all-steps check reaches it.
        let seq: Vec<(f64, f64)> = [1.0, 1.0, 3.0, 1.0, 3.0, 1.0]
            .iter()
            .enumerate()
            .map(|(i, &v)| (v, i as f64))
            .collect();
        let result = DeltaFeatureExtractor::analyze_numerical(&seq, 0.8);
        assert_eq!(result.delta_type, DeltaType::Divergent);
        assert_eq!(result.confidence, 0.0);
    }

    #[test]
    fn numerical_static_confidence_is_one_not_decay_lambda() {
        // A sequence that does not move is fully determined: confidence 1.0 even
        // with decay_lambda 0.8. Covers the zero-difference path and the M = 1 path.
        let flat = vec![(5.0, T0), (5.0, T1), (5.0, T2)];
        let flat_result = DeltaFeatureExtractor::analyze_numerical(&flat, 0.8);
        assert_eq!(flat_result.delta_type, DeltaType::Static);
        assert_eq!(flat_result.confidence, 1.0);

        let single = vec![(42.0, T0)];
        let single_result = DeltaFeatureExtractor::analyze_numerical(&single, 0.8);
        assert_eq!(single_result.delta_type, DeltaType::Static);
        assert_eq!(single_result.confidence, 1.0);
    }

    #[test]
    fn numerical_empty_sequence_is_static_with_zero_terminal() {
        // An empty sequence is STATIC with terminal value "0.0" (Swift's
        // Double.description of 0.0), full score and full confidence.
        let result = DeltaFeatureExtractor::analyze_numerical(&[], 0.8);
        assert_eq!(result.delta_type, DeltaType::Static);
        assert_eq!(result.terminal_value, "0.0");
        assert_eq!(result.convergence_score, 1.0);
        assert_eq!(result.confidence, 1.0);
        assert!(result.slope.is_none());
    }

    // --- R-113 categorical DIVERGENT (SUBSTRATEML_SPEC § 5.24.2) ---

    #[test]
    fn categorical_divergent_reports_trailing_match_score() {
        // A, B, C, D: the terminal D matches only the final observation, so k = 1,
        // M = 4, C = 0.25 < 0.5 and the sequence is DIVERGENT. C is reported in
        // convergence_score; confidence stays 0.0.
        let seq = vec![
            ("A".to_string(), T0),
            ("B".to_string(), T1),
            ("C".to_string(), T2),
            ("D".to_string(), T3),
        ];
        let result = DeltaFeatureExtractor::analyze_categorical(&seq, 0.5);
        assert_eq!(result.delta_type, DeltaType::Divergent);
        assert!((result.convergence_score - 0.25).abs() < 1e-6,
            "expected convergence_score = C = 0.25, got {}", result.convergence_score);
        assert_eq!(result.confidence, 0.0);
    }

    // --- R-113 terminal_value formatting (Swift Double.description) ---

    #[test]
    fn swift_double_description_decimal_boundary_at_1e_minus_4() {
        // 1e-4 is the lowest magnitude in decimal form; 9.9999e-5 is just below it.
        assert_eq!(swift_double_description(1e-4), "0.0001");
        assert_eq!(swift_double_description(9.9999e-5), "9.9999e-05");
    }

    #[test]
    fn swift_double_description_integer_boundary_at_2_pow_53() {
        // 2^53 is the largest decimal integer; 2^53 + 2 switches to exponent form.
        assert_eq!(swift_double_description(9007199254740992.0), "9007199254740992.0");
        assert_eq!(swift_double_description(9007199254740994.0), "9.007199254740994e+15");
    }

    #[test]
    fn swift_double_description_specials() {
        assert_eq!(swift_double_description(f64::NAN), "nan");
        assert_eq!(swift_double_description(f64::INFINITY), "inf");
        assert_eq!(swift_double_description(f64::NEG_INFINITY), "-inf");
        assert_eq!(swift_double_description(0.0), "0.0");
        assert_eq!(swift_double_description(-0.0), "-0.0");
    }

    #[test]
    fn swift_double_description_decimal_with_point_zero() {
        assert_eq!(swift_double_description(1.0), "1.0");
        assert_eq!(swift_double_description(-2.0), "-2.0");
        assert_eq!(swift_double_description(0.00012), "0.00012");
        assert_eq!(swift_double_description(1000000000000000.0), "1000000000000000.0");
    }

    #[test]
    fn swift_double_description_exponent_form_has_signed_two_digit_exponent() {
        assert_eq!(swift_double_description(1e16), "1e+16");
        assert_eq!(swift_double_description(-1e16), "-1e+16");
        assert_eq!(swift_double_description(1e-5), "1e-05");
        assert_eq!(swift_double_description(-1e-5), "-1e-05");
        assert_eq!(swift_double_description(1e-100), "1e-100");
        assert_eq!(swift_double_description(1e22), "1e+22");
        assert_eq!(swift_double_description(5e-324), "5e-324");
        assert_eq!(swift_double_description(f64::MAX), "1.7976931348623157e+308");
    }

    /// Exact ties: the value sits exactly midway between two shortest candidates, and
    /// Swift keeps the candidate whose last digit is even. Rust's shortest form keeps the
    /// upper candidate in both layouts, so the lower-even cases fail without the tie rule.
    /// The upper-even cases are controls that pass either way. The expected strings are
    /// Swift's Double.description output for the same input.
    #[test]
    fn swift_double_description_exact_ties_take_even_last_digit() {
        // The inputs are written as strings and parsed, so each literal is the exact double
        // the shared table names. A Rust float literal with this many digits trips clippy's
        // excessive_precision lint. Parsing is correctly rounded, the same as the table path.
        let exact = |s: &str| s.parse::<f64>().expect("tie input is a valid f64");
        // Decimal layout, lower candidate is even.
        assert_eq!(swift_double_description(exact("1000000000000000.25")), "1000000000000000.2");
        // Decimal layout, upper candidate is even. Control.
        assert_eq!(swift_double_description(exact("1000000000000000.75")), "1000000000000000.8");
        assert_eq!(swift_double_description(exact("90907150651167.625")), "90907150651167.62");
        assert_eq!(swift_double_description(exact("270185706852.828125")), "270185706852.82812");
        assert_eq!(swift_double_description(exact("-15673956658564.5625")), "-15673956658564.562");
        // Exponent layout (below 1e-4), lower candidate is even.
        assert_eq!(
            swift_double_description(exact("0.000061511993408203125")),
            "6.151199340820312e-05"
        );
        assert_eq!(
            swift_double_description(exact("-0.000061511993408203125")),
            "-6.151199340820312e-05"
        );
        // Exponent layout, upper candidate is even. Control.
        assert_eq!(
            swift_double_description(exact("0.000062465667724609375")),
            "6.246566772460938e-05"
        );
    }
}
