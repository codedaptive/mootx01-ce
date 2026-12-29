//! `EstateCoordinator::union_best_mmr_lambda`: Adaptive MMR λ from the step 8 adaptive weights,
//! applied at step 10: λ = clamp(0.7 − (weights.diversity − 0.1) × 0.5, 0.5, 0.9).

use super::*;

impl EstateCoordinator {
    // MARK: - UnionBest step 10 — greedy MMR with windowed tie resolution

    /// Adaptive MMR λ from the step 8 adaptive weights, applied at step 10:
    /// λ = clamp(0.7 − (weights.diversity − 0.1) × 0.5, 0.5, 0.9).
    ///
    /// `diversity` is 0.1 at base (λ = 0.7) and rises to 0.25 when the union
    /// profile reports redundancy > 0.5 (λ = 0.625), so a candidate buffer
    /// dominated by near-duplicates pushes the selection toward diversity.
    /// The clamp keeps relevance the majority term (λ ≥ 0.5) and never
    /// disables the diversity term (λ ≤ 0.9). `RecallTuningManifest.mmr_lambda`
    /// is not consulted at step 10.
    pub(super) fn union_best_mmr_lambda(diversity: f32) -> f32 {
        (0.7 - (diversity - 0.1) * 0.5).max(0.5).min(0.9)
    }
}
