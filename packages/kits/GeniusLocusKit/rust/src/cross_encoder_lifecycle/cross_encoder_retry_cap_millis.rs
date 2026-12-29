// CROSS_ENCODER_RETRY_CAP_MILLIS: the longest retry wait.

/// The longest retry wait, in milliseconds (30 minutes): the doubling stops
/// here, so a lane that stays dark is still tried twice an hour.
pub const CROSS_ENCODER_RETRY_CAP_MILLIS: i64 = 30 * 60 * 1000;
