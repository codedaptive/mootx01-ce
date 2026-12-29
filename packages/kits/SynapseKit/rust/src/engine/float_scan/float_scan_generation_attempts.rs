//! `FLOAT_SCAN_GENERATION_ATTEMPTS`: the float table scan's retry budget.

/// Times a scan is attempted when the serving generation moves under it (see
/// [`scan_under_stable_serving_generation`]). A flip is rare and quick, so a
/// scan that loses the race this many times in a row is reported, not retried
/// forever.
pub const FLOAT_SCAN_GENERATION_ATTEMPTS: usize = 3;
