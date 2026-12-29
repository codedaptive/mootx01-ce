use persistence_kit::types::{ColumnType, TypedValue};

/// Convert a raw CSV cell string to a `TypedValue` given the known column type.
///
/// Empty string → `TypedValue::Null`. For a nonempty FLOAT cell, only finite f64
/// parses become `TypedValue::Float`; otherwise the original parsed-cell text is
/// kept, preserving its spelling without admitting an unsupported nonfinite FLOAT.
pub(super) fn parse_vault_csv_cell(cell: &str, col_type: ColumnType) -> TypedValue {
    if cell.is_empty() {
        return TypedValue::Null;
    }
    match col_type {
        ColumnType::Int => cell
            .parse::<i64>()
            .map(TypedValue::Int)
            .unwrap_or_else(|_| TypedValue::Text(cell.to_string())),
        ColumnType::Float => match cell.parse::<f64>() {
            Ok(value) if value.is_finite() => TypedValue::Float(value),
            _ => TypedValue::Text(cell.to_string()),
        },
        ColumnType::Bool => match cell.to_lowercase().as_str() {
            "true" | "1" | "yes" => TypedValue::Bool(true),
            "false" | "0" | "no" => TypedValue::Bool(false),
            _ => TypedValue::Text(cell.to_string()),
        },
        _ => TypedValue::Text(cell.to_string()),
    }
}
