//! The per-call row cap.

/// Maximum rows processed per call.
///
/// Rationale: work is O(rows_scored × column_count). At 10,000 rows × 20
/// columns that is 200,000 operations, well under 10 ms on modern hardware. Rows past the cap are
/// silently skipped; pre-filter or sample larger datasets.
pub const SCAN_CAP: usize = 10_000;
