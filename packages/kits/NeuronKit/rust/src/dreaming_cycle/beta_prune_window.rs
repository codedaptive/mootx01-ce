// beta_prune_window.rs
//
// REM-BETA's default age-prune window (S-623): 14 days, two BETA periods, the
// same span as OMEGA's retire window. BETA runs weekly, so an unconfident pair
// lives at most this window plus one BETA period (21 days) after its last
// co-recall. A policy saved without the field loads this default, never 0.0,
// which would prune every unconfident pair on the next BETA.

/// Default REM-BETA age-prune window in seconds: 14 days. Twin of Swift
/// `DreamingPolicy.defaultBetaPruneWindowSeconds`.
pub const DEFAULT_BETA_PRUNE_WINDOW_SECS: f64 = 1_209_600.0;

/// Serde default for `DreamingPolicy::beta_prune_window_secs`.
pub(super) fn default_beta_prune_window_secs() -> f64 {
    DEFAULT_BETA_PRUNE_WINDOW_SECS
}
