//! `FLOAT_SCAN_MIN_PAGE_ROWS`: the fewest rows a scan page holds.

/// Fewest rows a page may hold. Keeps very wide vectors from degrading to
/// one query per row.
pub const FLOAT_SCAN_MIN_PAGE_ROWS: usize = 32;
