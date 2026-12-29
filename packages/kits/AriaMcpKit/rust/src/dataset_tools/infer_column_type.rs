//! `infer_column_type`: a column type inferred from sample cells.

use persistence_kit::types::ColumnType;

/// Infer the column type from a sample of non-nil string values.
///
/// Strategy: if every sample parses as Int64 → Int;
/// if every sample parses as finite f64 → Float; else Text.
/// Empty samples default to Text.
pub(super) fn infer_column_type(values: &[&str]) -> ColumnType {
    if values.is_empty() {
        return ColumnType::Text;
    }
    if values.iter().all(|s| s.parse::<i64>().is_ok()) {
        return ColumnType::Int;
    }
    if values.iter().all(|s| s.parse::<f64>().is_ok_and(|d| d.is_finite())) {
        return ColumnType::Float;
    }
    ColumnType::Text
}
