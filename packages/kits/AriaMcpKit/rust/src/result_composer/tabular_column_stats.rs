//! `TabularColumnStats`, one column's statistics in an S6 stats result.

/// Per-column statistics for one column in an S6 dataset stats result.
pub struct TabularColumnStats {
    pub name: String,
    pub count: usize,
    pub nulls: usize,
    pub distinct: usize,
    /// Numeric stats; None for text columns.
    pub min: Option<String>,
    pub max: Option<String>,
    pub mean: Option<String>,
    pub stddev: Option<String>,
}
