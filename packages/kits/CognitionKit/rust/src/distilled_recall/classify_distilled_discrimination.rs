//! The distilled-recall discrimination classifier.

use super::DistilledDiscriminationLevel;

// MARK: - Discrimination classifier

/// Classify how well the search scores separate the top match from the
/// rest. Thresholds mirror AriaMcpKit RecallDiscrimination:
///   HIGH_MARGIN = 0.25, LOW_MARGIN = 0.05, LOW_SPREAD = 0.15, EPS = 1e-9.
pub fn classify_distilled_discrimination(scores: &[f64]) -> DistilledDiscriminationLevel {
    if scores.len() < 2 {
        return DistilledDiscriminationLevel::Single;
    }
    let s0 = scores[0];
    let s1 = scores[1];
    let s_last = scores[scores.len() - 1];
    let denom = s0.abs().max(1e-9);
    let top_gap = (s0 - s1) / denom;
    let spread = (s0 - s_last) / denom;
    if top_gap >= 0.25 {
        return DistilledDiscriminationLevel::High;
    }
    if top_gap < 0.05 && spread < 0.15 {
        return DistilledDiscriminationLevel::Low;
    }
    DistilledDiscriminationLevel::Medium
}
