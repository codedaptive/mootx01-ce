// CROSS_ENCODER_RETRY_START_MILLIS: the wait before the first retry of a failed load.

/// The wait before the first retry of a failed load, in milliseconds (30
/// seconds): long enough not to hammer a machine that is out of memory or
/// busy, short enough that a transient refusal clears within a minute. Each
/// further consecutive failure doubles the wait.
pub const CROSS_ENCODER_RETRY_START_MILLIS: i64 = 30 * 1000;
