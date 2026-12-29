// autonomic_governor/system_time_to_nanos.rs
//
// The `system_time_to_nanos` function.

use std::time::{SystemTime, UNIX_EPOCH};

/// Convert a `SystemTime` to nanoseconds since the Unix epoch (`i64`).
///
/// The standing-signal scheduler takes integer nanosecond time (1e9 per second)
/// so its conformance vectors compare as integers. `tick()` and `request_fire`
/// convert their injected `SystemTime` with this helper. The daemon pumps take
/// epoch seconds (`now_epoch_secs`); estate sinks take epoch milliseconds.
/// Pre-epoch instants clamp to 0 (the scheduler never sees negative time in practice).
pub(super) fn system_time_to_nanos(t: SystemTime) -> i64 {
    t.duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos().min(i64::MAX as u128) as i64)
        .unwrap_or(0)
}
