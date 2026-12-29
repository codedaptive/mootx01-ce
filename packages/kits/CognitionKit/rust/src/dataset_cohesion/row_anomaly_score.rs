//! One row's anomaly score.

/// Anomaly score for one row.
#[derive(Debug, Clone, PartialEq)]
pub struct RowAnomalyScore {
    /// Zero-based index of the row in the input slice.
    pub row_index: usize,
    /// Sum of per-column anomaly signals for this row. f64 throughout.
    pub score: f64,
}
