//! The walk-recall stop criterion.

use super::STOP_THRESHOLD;

/// Division-by-zero guard matching `RecallDiscrimination.EPS`.
pub(super) const EPS: f64 = 1e-9;

// MARK: - Stop criterion helper

/// True when the score list meets the stop criterion (topGap ≥ STOP_THRESHOLD).
///
///   topGap = (s0 - s1) / max(|s0|, eps)  ≥  STOP_THRESHOLD (0.25)
///
/// Edge cases:
///   - Empty list: not confident, so the ladder escalates. Stage 1 finding nothing
///     is a signal to try harder.
///   - Single item: confident, so the ladder stops. There is nothing to
///     disambiguate, and Stage 2 cannot improve on a single-result list.
pub fn is_confident(scores: &[f64]) -> bool {
    if scores.is_empty() {
        return false;
    }
    if scores.len() < 2 {
        return true;
    }
    let s0 = scores[0];
    let s1 = scores[1];
    let denom = s0.abs().max(EPS);
    let top_gap = (s0 - s1) / denom;
    top_gap >= STOP_THRESHOLD
}
