//! `parse_typed_value`: one raw string cell to a typed value.

use persistence_kit::types::{ColumnType, TypedValue};

/// Convert a raw string cell (or None for empty/missing) to a TypedValue.
/// Nonfinite numeric strings remain text to preserve the supplied value and spelling.
pub(super) fn parse_typed_value(raw: Option<&str>, col_type: ColumnType) -> TypedValue {
    let s = match raw {
        None => return TypedValue::Null,
        Some(s) => s,
    };
    match col_type {
        ColumnType::Int => {
            if let Ok(i) = s.parse::<i64>() {
                TypedValue::Int(i)
            } else if s.is_empty() {
                TypedValue::Null
            } else {
                TypedValue::Text(s.to_string())
            }
        }
        ColumnType::Float => {
            if let Some(d) = s.parse::<f64>().ok().filter(|d| d.is_finite()) {
                TypedValue::Float(d)
            } else if s.is_empty() {
                TypedValue::Null
            } else {
                TypedValue::Text(s.to_string())
            }
        }
        ColumnType::Bool => match s.to_lowercase().as_str() {
            "true" | "1" | "yes" => TypedValue::Bool(true),
            "false" | "0" | "no" => TypedValue::Bool(false),
            _ => TypedValue::Text(s.to_string()),
        },
        ColumnType::Text => TypedValue::Text(s.to_string()),
        // Other column types are stored as text.
        _ => TypedValue::Text(s.to_string()),
    }
}
