//! The bounds every lens argument is clamped to.
//!
//! One family of constants shared by several lens files, so they live together
//! in one file.

pub(super) const RESULT_LIMIT: usize = 500;
pub(super) const WALK_LENGTH_LIMIT: usize = 100_000;

/// Three years in milliseconds, the window ceiling for a lens scan.
pub(super) const MAXIMUM_WINDOW_MILLIS: i64 = (3.0 * 365.25 * 24.0 * 60.0 * 60.0 * 1000.0) as i64;
