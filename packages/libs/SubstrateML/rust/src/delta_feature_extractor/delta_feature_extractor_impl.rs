// delta_feature_extractor/delta_feature_extractor_impl.rs
//
// Inherent impl of `DeltaFeatureExtractor`: the categorical analysis.

use super::{DeltaAnalysis, DeltaFeatureExtractor, DeltaType};

impl DeltaFeatureExtractor {
    /// Classify an ordered categorical sequence (REL.object, ENT.value).
    ///
    /// - `sequence`: (value, timestamp_epoch_seconds) pairs in chronological order.
    /// - `decay_lambda`: type-specific decay rate (default 0.5 for REL/ENT, SUBSTRATEML_SPEC § 5.24.2).
    ///
    /// Detection order: STATIC → OSCILLATING → CONVERGENT → DIVERGENT.
    pub fn analyze_categorical(sequence: &[(String, f64)], decay_lambda: f32) -> DeltaAnalysis {
        let m = sequence.len();

        if m <= 1 {
            let terminal = sequence.first().map(|(v, _)| v.clone()).unwrap_or_default();
            return DeltaAnalysis {
                delta_type: DeltaType::Static,
                terminal_value: terminal,
                convergence_score: 1.0,
                slope: None,
                confidence: 1.0,
            };
        }

        // STATIC: all values identical.
        let first = &sequence[0].0;
        if sequence.iter().all(|(v, _)| v == first) {
            return DeltaAnalysis {
                delta_type: DeltaType::Static,
                terminal_value: first.clone(),
                convergence_score: 1.0,
                slope: None,
                confidence: 1.0,
            };
        }

        let terminal_value = sequence[m - 1].0.clone();

        // OSCILLATING: period-2 pattern on last 4 observations (A→B→A→B).
        // Checked BEFORE convergence so an
        // oscillating sequence with low decay_lambda isn't misclassified as
        // CONVERGENT.
        if m >= 4 {
            let last4 = &sequence[m - 4..];
            let (a0, b0, a1, b1) = (&last4[0].0, &last4[1].0, &last4[2].0, &last4[3].0);
            if a0 == a1 && b0 == b1 && a0 != b0 {
                return DeltaAnalysis {
                    delta_type: DeltaType::Oscillating,
                    terminal_value,
                    convergence_score: 0.0,
                    slope: None,
                    confidence: 0.0,
                };
            }
        }

        // Convergence score: k = length of consecutive trailing run matching terminal.
        let mut k = 0usize;
        for (val, _) in sequence.iter().rev() {
            if val == &terminal_value {
                k += 1;
            } else {
                break;
            }
        }
        let convergence_score = k as f32 / m as f32;

        // CONVERGENT: convergence score meets or exceeds decay_lambda threshold.
        if convergence_score >= decay_lambda {
            return DeltaAnalysis {
                delta_type: DeltaType::Convergent,
                terminal_value,
                convergence_score,
                slope: None,
                confidence: convergence_score,
            };
        }

        // DIVERGENT: no classifiable pattern. The score C is still reported so a
        // caller can see how far the trailing run got; confidence stays 0.0.
        DeltaAnalysis {
            delta_type: DeltaType::Divergent,
            terminal_value,
            convergence_score,
            slope: None,
            confidence: 0.0,
        }
    }
}
