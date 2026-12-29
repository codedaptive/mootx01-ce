//! commands/wall_now_millis.rs — the command-boundary wall clock every command shares.

/// Milliseconds since the Unix epoch. Commands read it at their boundary and
/// pass the instant down as an argument. A clock set before the epoch
/// reads 0. `as_millis` gives a `u128` and the estate stores `i64`
/// milliseconds, so the value saturates at `i64::MAX` rather than wrapping
/// to a negative instant.
pub(crate) fn wall_now_millis() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis()
        .min(i64::MAX as u128) as i64
}
