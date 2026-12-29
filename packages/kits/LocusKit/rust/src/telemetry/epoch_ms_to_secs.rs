/// Convert epoch milliseconds to the epoch seconds required by telemetry.
///
/// Millisecond integers with magnitude below 2^53 convert to f64 exactly. The
/// single division by 1000.0 is correctly rounded, so 1_700_000_000_500 becomes
/// exactly 1_700_000_000.5 seconds, preserving its fractional second.
pub(crate) fn epoch_ms_to_secs(now_ms: i64) -> f64 {
    now_ms as f64 / 1000.0
}
