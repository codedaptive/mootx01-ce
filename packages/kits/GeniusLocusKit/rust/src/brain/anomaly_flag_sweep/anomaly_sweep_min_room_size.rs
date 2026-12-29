// brain/anomaly_flag_sweep/anomaly_sweep_min_room_size.rs — the smallest
// container the z-score runs on.

/// Minimum drawers per container to run the z-score computation (§11.18).
///
/// Below this threshold the standard deviation is either zero or
/// statistically unstable. All drawers in under-threshold containers have
/// bit 26 cleared — not anomalous by definition.
pub const ANOMALY_SWEEP_MIN_ROOM_SIZE: usize = 3;
