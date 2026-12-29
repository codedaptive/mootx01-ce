// anticipation/anticipate.rs
//
// The `anticipate` function.

use substrate_ml::action_outcome::ActionOutcomeMatrix;
use substrate_types::hlc::HLC;

use super::{ActionObservation, ActionPrediction};

/// Rank the actions that reach `target_outcome`, learned from `observations`, by
/// Wilson lower bound (descending) — returning the top `k` actions seen at least
/// `min_observations` times. Events are category-keyed, so HLC ordering is
/// irrelevant: every observation is recorded at `HLC::zero()` (recency is a
/// separate concern — theme weather). No observations or `k == 0` ⇒ empty
/// (C-16).
pub fn anticipate(
    observations: &[ActionObservation],
    target_outcome: u8,
    k: usize,
    min_observations: u32,
) -> Vec<ActionPrediction> {
    if observations.is_empty() || k == 0 {
        return Vec::new();
    }

    // Feed the observations into the gated matrix; the matrix owns the math (I-17).
    let mut matrix = ActionOutcomeMatrix::new();
    for o in observations {
        // action/outcome are 6-bit bitmap categories (o07/o08); the matrix key
        // asserts on values >= 64, so out-of-range observations are skipped
        // rather than panicking on a caller byte; closed-enum callers are unaffected.
        if o.action >= 64 || o.outcome >= 64 {
            continue;
        }
        matrix.observe(o.action, o.outcome, o.success, HLC::zero());
    }

    // Read the cells for the target outcome, keeping those seen at least
    // min_observations times. success_rate carries the Wilson lower bound — the
    // same conservative signal the ranking uses (INTERFACE § 2). The matrix
    // computes the bound per cell (I-17); the lens does not.
    let mut candidates: Vec<ActionPrediction> = matrix
        .cells
        .iter()
        .filter(|(key, cell)| {
            key.outcome_category == target_outcome && cell.total_count >= min_observations
        })
        .map(|(key, cell)| ActionPrediction {
            action: key.action_kind,
            success_rate: cell.wilson_lower_bound(),
            count: cell.total_count,
        })
        .collect();

    // Rank by Wilson lower bound descending; ties by count descending, then
    // action ascending (the primitive's documented tie-break — C-17). Cap to k.
    candidates.sort_by(|a, b| {
        b.success_rate
            .partial_cmp(&a.success_rate)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| b.count.cmp(&a.count))
            .then_with(|| a.action.cmp(&b.action))
    });
    candidates.truncate(k);
    candidates
}
