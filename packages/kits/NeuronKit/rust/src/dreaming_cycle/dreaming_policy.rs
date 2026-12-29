// dreaming_cycle/dreaming_policy.rs
//
// The `DreamingPolicy` struct.

use serde::{Deserialize, Serialize};

/// Dreaming-policy gates the cycle reads (NEURONKIT_SPEC § 12.5, § 9 C-1).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct DreamingPolicy {
    /// Reward threshold (spec default 0.6).
    pub min_success_rate: f32,
    /// Minimum contrastive confidence (spec default 0.7).
    pub min_confidence: f32,
    /// Minimum co-occurrence attempts (spec default 3).
    pub min_attempts: i64,
    /// Tick cadence in milliseconds (spec default 300_000). Used by the
    /// `.timer` and `.hybrid` trigger modes; ignored by `.event`.
    pub tick_interval_ms: i64,
    /// Minimum pending dreaming-queue job count that triggers a cycle in
    /// `.event` and `.hybrid` modes. The host passes the count to
    /// `pump_on_event`; a cycle fires when that count meets or exceeds
    /// this threshold, indicating the estate has accumulated enough new
    /// recall activity to warrant dreaming. Default 1, C-1's
    /// `pending_count > 0` gate (any non-zero pending count triggers the
    /// event path). Ignored by `.timer` mode.
    pub event_observation_threshold: i64,
    /// REM-BETA's age-prune window in seconds (S-623): a pair not co-recalled
    /// for longer than this is dropped unless it is confident on both counts.
    /// A policy saved without the field loads `DEFAULT_BETA_PRUNE_WINDOW_SECS`,
    /// never 0.0, which would prune every unconfident pair on the next BETA.
    #[serde(default = "super::beta_prune_window::default_beta_prune_window_secs")]
    pub beta_prune_window_secs: f64,
}
