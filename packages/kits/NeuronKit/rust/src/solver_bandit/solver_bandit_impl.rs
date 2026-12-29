// solver_bandit/solver_bandit_impl.rs
//
// Inherent impl of `SolverBandit`.

use substrate_ml::random_walks::SplitMix64;
use substrate_ml::sampling::sample_beta;

use super::{DreamingTriggerMode, Arm, SolverBandit};
use super::all_modes::ALL_MODES;

impl SolverBandit {
    /// Construct a bandit with a uniform prior (α=1, β=1) on all arms.
    pub fn new() -> Self {
        Self {
            arms: ALL_MODES.iter().copied().map(Arm::new).collect(),
        }
    }

    /// Validate the bandit's arm count and posterior parameters after deserialisation.
    ///
    /// A persisted bandit with the wrong arm count (truncated JSON, schema
    /// mismatch) would cause `select` to access out-of-range indices or silently
    /// miss trigger modes. This method returns the bandit unchanged if the arm
    /// count and parameters are valid, or a fresh uniform-prior bandit otherwise.
    pub fn validate(self) -> Self {
        let count_ok = self.arms.len() == ALL_MODES.len();
        let params_ok = self.arms.iter().all(|a| {
            a.alpha > 0.0 && a.beta > 0.0 && a.alpha.is_finite() && a.beta.is_finite()
        });
        if count_ok && params_ok {
            self
        } else {
            Self::new()
        }
    }

    /// Select the trigger mode for the next cycle using Thompson Sampling.
    ///
    /// Draws θ_i ~ Beta(alpha_i, beta_i) for each arm; returns the arm with
    /// the highest sample. Ties break on stable arm order (ascending
    /// `ALL_MODES` index). `seed` is explicit for determinism — never calls
    /// any non-deterministic source internally.
    ///
    /// Guards against a zero-arm bandit (should not occur in production but
    /// can arise from a corrupt persisted state before `validate()` runs):
    /// returns `ALL_MODES[0]` (Timer) rather than panicking on an empty slice.
    pub fn select(&self, seed: u64) -> DreamingTriggerMode {
        if self.arms.is_empty() {
            return ALL_MODES[0];
        }
        let mut rng = SplitMix64::new(seed);
        let mut best_sample = f64::NEG_INFINITY;
        let mut best_mode = self.arms[0].mode;
        for arm in &self.arms {
            let sample = sample_beta(arm.alpha, arm.beta, &mut rng);
            if sample > best_sample {
                best_sample = sample;
                best_mode = arm.mode;
            }
        }
        best_mode
    }

    /// Observe one cycle outcome and update the arm's Beta posterior.
    ///
    /// `reward` is in `[0, 1]`. A Bernoulli threshold of 0.5 determines
    /// success: reward >= 0.5 increments alpha (success), reward < 0.5
    /// increments beta (failure).
    pub fn observe(&mut self, arm: DreamingTriggerMode, reward: f64) {
        if let Some(a) = self.arms.iter_mut().find(|a| a.mode == arm) {
            if reward >= 0.5 {
                a.alpha += 1.0;
            } else {
                a.beta += 1.0;
            }
        }
    }
}
