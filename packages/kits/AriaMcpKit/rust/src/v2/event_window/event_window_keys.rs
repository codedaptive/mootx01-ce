//! The two event-window wire names: one family of public constants of one
//! purpose, so they share one file.

/// Wire names. Both are stripped at the door on every call.
pub const START_KEY: &str = "start_date";
pub const END_KEY: &str = "end_date";
