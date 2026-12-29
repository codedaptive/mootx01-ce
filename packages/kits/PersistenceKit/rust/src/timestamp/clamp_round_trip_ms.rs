//! clamp_round_trip_ms: clamps an epoch-millisecond timestamp to the write floor and ceiling.

use super::{MAX_ROUND_TRIP_MS, MIN_ROUND_TRIP_MS};

/// Clamp an epoch-millisecond timestamp to [`MIN_ROUND_TRIP_MS`,
/// `MAX_ROUND_TRIP_MS`], warning on stderr when it had to.
pub fn clamp_round_trip_ms(ms: i64) -> i64 {
    if ms < MIN_ROUND_TRIP_MS {
        eprintln!(
            "[persistence_kit] WARNING: timestamp {} ms is below the RFC-3339 minimum year \
             (0001); clamping to {} to preserve round-trip. Investigate the upstream \
             source of this value.",
            ms, MIN_ROUND_TRIP_MS
        );
        MIN_ROUND_TRIP_MS
    } else if ms > MAX_ROUND_TRIP_MS {
        eprintln!(
            "[persistence_kit] WARNING: timestamp {} ms exceeds the RFC-3339 maximum year \
             (9999); clamping to {} to preserve round-trip. Investigate the upstream \
             source of this value.",
            ms, MAX_ROUND_TRIP_MS
        );
        MAX_ROUND_TRIP_MS
    } else {
        ms
    }
}
