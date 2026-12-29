//! `FLOAT_SCAN_MAX_PAGE_ROWS`: the most rows a scan page holds.

/// Most rows a page may hold. Keeps very narrow vectors from building a page
/// whose row bookkeeping alone is large.
pub const FLOAT_SCAN_MAX_PAGE_ROWS: usize = 4096;
