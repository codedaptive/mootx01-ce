//! `TabularQueryData`, a typed S6 dataset query result.

use super::TabularCellValue;

/// A typed S6 dataset query result.
pub struct TabularQueryData {
    pub dataset_id: String,
    pub dataset_name: String,
    /// Number of rows returned in this reply.
    pub returned: usize,
    /// Total matching rows before the limit; None when computing it would
    /// require a separate full scan (never silently paid per §8.10).
    pub total: Option<usize>,
    pub limit: usize,
    pub order_column: String,
    pub order_direction: String,
    pub columns: Vec<String>,
    /// Rows in caller order. Each element is one column value (None = NULL).
    /// Values must already be in the `columns` order.
    pub rows: Vec<Vec<Option<TabularCellValue>>>,
}
