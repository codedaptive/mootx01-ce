// brain/anomaly_flag_sweep/anomaly_sweep_default_threshold.rs — the default
// negative-cohesion z-score gate.

/// Default z-score threshold for the negative-cohesion anomaly gate (§11.18).
///
/// A drawer is flagged anomalous when its cohesion z-score ≤ −threshold.
/// Default 2.0 balances sensitivity against false-positive rate.
pub const ANOMALY_SWEEP_DEFAULT_THRESHOLD: f32 = 2.0;
