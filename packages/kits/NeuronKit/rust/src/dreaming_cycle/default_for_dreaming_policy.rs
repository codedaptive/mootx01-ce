// dreaming_cycle/default_for_dreaming_policy.rs
//
// `Default` for `DreamingPolicy`.

use super::{DreamingPolicy, DEFAULT_BETA_PRUNE_WINDOW_SECS};

impl Default for DreamingPolicy {
    /// Defaults 0.6 / 0.7 / 3 / 300_000 (NEURONKIT_SPEC § 12.5, § 9 C-1), 1
    /// (C-1's `pending_count > 0` gate), and the 14-day BETA prune window
    /// (S-623).
    fn default() -> Self {
        Self {
            min_success_rate: 0.6,
            min_confidence: 0.7,
            min_attempts: 3,
            tick_interval_ms: 300_000,
            event_observation_threshold: 1,
            beta_prune_window_secs: DEFAULT_BETA_PRUNE_WINDOW_SECS,
        }
    }
}
