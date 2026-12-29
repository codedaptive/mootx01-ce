//! `ColumnStats`: per-column aggregate statistics for a dataset column.

use crate::types::TypedValue;

/// Per-column aggregate statistics for a dataset column.
///
/// Computed in SQL: `COUNT`, `COUNT(DISTINCT …)`, `MIN`, `MAX`, null count.
/// Float values for REAL columns are `TypedValue::Float(f64)` — f64 only,
/// never f32 — guaranteeing identical JSON text across Swift and Rust legs.
/// `min` and `max` are `TypedValue::Null` when the column has no non-null rows.
#[derive(Debug, Clone, PartialEq)]
pub struct ColumnStats {
    /// Count of non-null values (`COUNT("col")` in SQL).
    pub count: i64,

    /// Count of distinct non-null values (`COUNT(DISTINCT "col")` in SQL).
    pub distinct_count: i64,

    /// Count of null values (`COUNT(*) - COUNT("col")` in SQL).
    pub null_count: i64,

    /// Minimum non-null value, or `TypedValue::Null` when no non-null values.
    pub min: TypedValue,

    /// Maximum non-null value, or `TypedValue::Null` when no non-null values.
    pub max: TypedValue,
}
