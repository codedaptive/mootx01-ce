// telemetry/now_secs.rs — the epoch-seconds clock telemetry timestamps read.

/// Produce the current time as epoch seconds (f64) for telemetry timestamps.
///
/// Used inside `report!` argument expressions — only evaluated when monitoring
/// is enabled. Never called on the disabled path.
#[inline(always)]
pub fn now_secs() -> f64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs_f64())
        .unwrap_or(0.0)
}
