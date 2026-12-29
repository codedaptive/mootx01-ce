//! The wall-clock read the clockless verb forms share.

use std::time::{SystemTime, UNIX_EPOCH};

/// The current time in epoch milliseconds: the clock read the clockless
/// verb forms share. Each of them reads it once and delegates to its `_at`
/// form, which takes the instant as a parameter (SPEC I-8). A clock set
/// before the epoch reads as 0.
/// `substrate_types::epoch_millis::epoch_millis_from_secs` does not fit
/// here: it converts seconds to milliseconds and reads no clock.
pub(crate) fn now_ms() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

#[cfg(test)]
#[path = "now_ms_tests.rs"]
mod tests;
