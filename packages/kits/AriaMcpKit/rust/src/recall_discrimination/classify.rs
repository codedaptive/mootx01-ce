//! `classify`: the discrimination level of a descending score list, with its threshold constants.

use super::DiscriminationLevel;

// ---------------------------------------------------------------------------
// Threshold constants (mirrored in RecallDiscrimination.swift)
// ---------------------------------------------------------------------------

/// Minimum relative gap (rank-1 vs rank-2) for a "not low" classification.
const LOW_MARGIN: f64 = 0.05;
/// Minimum relative spread (rank-1 vs last) for a "not low" classification.
const LOW_SPREAD: f64 = 0.15;
/// Minimum relative gap (rank-1 vs rank-2) for a "high" classification.
const HIGH_MARGIN: f64 = 0.25;
/// Epsilon prevents division by zero on all-zero score vectors.
const EPS: f64 = 1e-9;

/// Classify the discrimination level of an ordered score list.
///
/// `scores` must already be in descending order (highest first). This function
/// does NOT sort the input.
pub fn classify(scores: &[f64]) -> DiscriminationLevel {
    if scores.len() < 2 {
        return DiscriminationLevel::Single;
    }

    let s0 = scores[0];
    let s1 = scores[1];
    let s_last = scores[scores.len() - 1];

    // Denominator: magnitude of the top score, floored at EPS so a
    // zero-top-score list still produces well-defined ratios (all ratios
    // become 0 / EPS ≈ 0 → Low).
    let denom = s0.abs().max(EPS);
    let top_gap = (s0 - s1) / denom;
    let spread = (s0 - s_last) / denom;

    if top_gap >= HIGH_MARGIN {
        DiscriminationLevel::High
    } else if top_gap < LOW_MARGIN && spread < LOW_SPREAD {
        DiscriminationLevel::Low
    } else {
        DiscriminationLevel::Medium
    }
}
