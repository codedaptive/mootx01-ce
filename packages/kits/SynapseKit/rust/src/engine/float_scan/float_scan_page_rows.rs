//! `float_scan_page_rows`: rows per page from the byte budget.

use super::*;

/// Rows per page for a probe of `dim` floats under `budget_bytes`:
/// `budget / (4·dim + overhead)`, clamped to
/// [`FLOAT_SCAN_MIN_PAGE_ROWS`]..=[`FLOAT_SCAN_MAX_PAGE_ROWS`]. The Swift
/// port uses the same constants and the same formula.
pub fn float_scan_page_rows(dim: usize, budget_bytes: usize) -> usize {
    let row_bytes = dim
        .saturating_mul(4)
        .saturating_add(FLOAT_SCAN_ROW_OVERHEAD_BYTES);
    (budget_bytes / row_bytes).clamp(FLOAT_SCAN_MIN_PAGE_ROWS, FLOAT_SCAN_MAX_PAGE_ROWS)
}
