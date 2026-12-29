use persistence_kit::types::ColumnType;

/// Convert a `DatasetColumnSummary` `data_type` label string back to a
/// `ColumnType` for `DatasetSchema` column declarations.
///
/// Parses the labels stored by `DatasetTools` at handle creation time
/// ("INT", "FLOAT", "TEXT", "BOOL", etc.). Case-insensitive; unknown labels
/// default to `ColumnType::Text`.
pub(super) fn column_type_from_label(label: &str) -> ColumnType {
    match label.to_uppercase().as_str() {
        "INT" | "INTEGER" => ColumnType::Int,
        "FLOAT" | "REAL" | "DOUBLE" => ColumnType::Float,
        "BOOL" | "BOOLEAN" => ColumnType::Bool,
        "UUID" => ColumnType::Uuid,
        "BITMAP" => ColumnType::Bitmap,
        "TIMESTAMP" => ColumnType::Timestamp,
        _ => ColumnType::Text,
    }
}
