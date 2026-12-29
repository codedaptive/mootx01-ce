//! Temporal recall's sliding-window pad cap: the recipe widens the window up to this many days each side.

/// Sliding-window hard cap (ruling Q2): the window widens ±1 day at a time while
/// members < limit, and never beyond ±10 days.
pub const TEMPORAL_MAX_PAD_DAYS: i64 = 10;
