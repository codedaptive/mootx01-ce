//! The configured busy timeout as a `Duration`.

use super::*;

/// A configured busy timeout in seconds as the `Duration` rusqlite's
/// `busy_timeout` accepts, without a conversion that can panic (house style:
/// no unguarded narrowing). `Duration::from_secs_f64` panics on a negative,
/// NaN or overflowing value, and rusqlite panics on a timeout above
/// `i32::MAX` milliseconds, so every open (the ordinary constructor, the
/// admission open) converts through here:
///
/// - not a positive number (zero, negative, NaN, -infinity): no wait, which
///   SQLite treats as "no busy handler";
/// - at or past `i32::MAX` milliseconds (about 24.8 days), +infinity
///   included: `i32::MAX` milliseconds;
/// - anything else: truncated toward zero to whole milliseconds.
///
/// The same mapping as the Swift port's `busyTimeoutMilliseconds`.
pub(super) fn busy_timeout_of(secs: f64) -> Duration {
    let millis = secs * 1000.0;
    if !(millis > 0.0) {
        return Duration::ZERO;
    }
    let ceiling = i32::MAX as f64;
    if millis >= ceiling {
        return Duration::from_millis(i32::MAX as u64);
    }
    // In (0, i32::MAX): the cast drops the fraction and cannot saturate.
    Duration::from_millis(millis as u64)
}
