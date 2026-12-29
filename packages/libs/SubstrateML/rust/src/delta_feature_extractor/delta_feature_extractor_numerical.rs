// delta_feature_extractor/delta_feature_extractor_numerical.rs
//
// The numerical analysis of `DeltaFeatureExtractor` (mirrors DeltaFeatureExtractor+Numerical.swift).

use super::swift_double_description::swift_double_description;
use super::{DeltaAnalysis, DeltaFeatureExtractor, DeltaType};

impl DeltaFeatureExtractor {
    /// Classify an ordered numerical sequence (NUM.value).
    ///
    /// - `sequence`: (value, timestamp_epoch_seconds) pairs in chronological order.
    ///   An empty sequence is STATIC with terminal value "0.0".
    /// - `decay_lambda`: confidence reported for MONOTONE (default 0.8 for NUM,
    ///   SUBSTRATEML_SPEC § 5.24.2). STATIC always reports confidence 1.0.
    ///
    /// Detection order: STATIC → MONOTONE → OSCILLATING → DIVERGENT.
    /// OSCILLATING requires the sign to strictly alternate across every step
    /// (M >= 3); a zero difference breaks the alternation.
    /// Slope = average of consecutive differences (f64→f32 cast).
    pub fn analyze_numerical(sequence: &[(f64, f64)], decay_lambda: f32) -> DeltaAnalysis {
        let m = sequence.len();

        if m <= 1 {
            // An empty sequence reports the value 0.0, matching the Swift port's
            // `sequence.isEmpty ? 0.0 : sequence[0].value`.
            let value = sequence.first().map(|(v, _)| *v).unwrap_or(0.0);
            return DeltaAnalysis {
                delta_type: DeltaType::Static,
                terminal_value: swift_double_description(value),
                convergence_score: 1.0,
                slope: None,
                confidence: 1.0,
            };
        }

        let terminal_value = swift_double_description(sequence[m - 1].0);

        // Compute consecutive differences.
        let diffs: Vec<f64> = sequence.windows(2).map(|w| w[1].0 - w[0].0).collect();

        let positive = diffs.iter().filter(|&&d| d > 0.0).count();
        let negative = diffs.iter().filter(|&&d| d < 0.0).count();

        // STATIC: all values identical (all differences are zero). Confidence is
        // 1.0 because a flat sequence is fully determined; decay_lambda does not apply.
        if positive == 0 && negative == 0 {
            return DeltaAnalysis {
                delta_type: DeltaType::Static,
                terminal_value,
                convergence_score: 1.0,
                slope: None,
                confidence: 1.0,
            };
        }

        // MONOTONE: all differences share the same sign (all up or all down).
        // Slope = average rate of change across the sequence.
        if positive == m - 1 || negative == m - 1 {
            let slope = (diffs.iter().sum::<f64>() / diffs.len() as f64) as f32;
            return DeltaAnalysis {
                delta_type: DeltaType::Monotone,
                terminal_value,
                convergence_score: 1.0,
                slope: Some(slope),
                confidence: decay_lambda,
            };
        }

        // OSCILLATING: the sign strictly alternates across every consecutive step,
        // for any M >= 3 (two or more differences). A zero difference has no sign and
        // breaks the alternation, so a flat step anywhere makes the sequence DIVERGENT.
        if diffs.len() >= 2 {
            let signs: Vec<i32> = diffs
                .iter()
                .map(|&d| if d > 0.0 { 1 } else if d < 0.0 { -1 } else { 0 })
                .collect();
            if signs.iter().all(|&s| s != 0) && signs.windows(2).all(|w| w[0] == -w[1]) {
                return DeltaAnalysis {
                    delta_type: DeltaType::Oscillating,
                    terminal_value,
                    convergence_score: 0.0,
                    slope: None,
                    confidence: 0.0,
                };
            }
        }

        // DIVERGENT: no classifiable pattern.
        DeltaAnalysis {
            delta_type: DeltaType::Divergent,
            terminal_value,
            convergence_score: 0.0,
            slope: None,
            confidence: 0.0,
        }
    }
}
