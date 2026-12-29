//! MAX_ROUND_TRIP_MS: the write ceiling, 9999-12-31T23:59:59.999Z in epoch milliseconds.

/// 9999-12-31T23:59:59.999Z in epoch milliseconds: the write ceiling. It keeps
/// the last millisecond of 9999.
pub const MAX_ROUND_TRIP_MS: i64 = 253_402_300_799_999;
