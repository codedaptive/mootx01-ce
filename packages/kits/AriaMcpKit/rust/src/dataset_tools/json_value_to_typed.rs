//! `json_value_to_typed`: a JSON value to a typed value, with the lossless float-to-integer check it uses.

use serving_lib::JsonValue;

use persistence_kit::types::{ColumnType, TypedValue};

use super::parse_typed_value::parse_typed_value;

/// Convert a JsonValue to TypedValue, optionally using a column type hint.
///
/// Type inference on string JsonValues without a hint: try Int64, then finite f64, else Text.
pub(crate) fn json_value_to_typed(jv: &JsonValue, hint: Option<ColumnType>) -> TypedValue {
    match jv {
        JsonValue::Null => TypedValue::Null,
        JsonValue::Bool(b) => TypedValue::Bool(*b),
        JsonValue::Integer(i) => TypedValue::Int(*i),
        JsonValue::Double(d) => {
            // Promote to int if hint demands it and the value is losslessly representable.
            if let Some(ColumnType::Int) = hint {
                if let Some(i) = int64_exact(*d) {
                    return TypedValue::Int(i);
                }
            }
            TypedValue::Float(*d)
        }
        JsonValue::String(s) => {
            if let Some(hint_type) = hint {
                parse_typed_value(Some(s.as_str()), hint_type)
            } else {
                // Type inference: try Int64, then finite f64, else text.
                if let Ok(i) = s.parse::<i64>() {
                    TypedValue::Int(i)
                } else if let Some(d) = s.parse::<f64>().ok().filter(|d| d.is_finite()) {
                    TypedValue::Float(d)
                } else {
                    TypedValue::Text(s.clone())
                }
            }
        }
        JsonValue::Object(_) | JsonValue::Array(_) => {
            // Nested structures are stored as text (no nested-document storage).
            TypedValue::Text(format!("{:?}", jv))
        }
    }
}

/// Lossless f64 → i64 conversion: finite, whole-valued and in range, else None
/// (the `Int64(exactly:)` contract on the Swift side).
fn int64_exact(d: f64) -> Option<i64> {
    // The exclusive 2^63 bound is exact; i64::MAX as f64 rounds up to it
    // and would admit a saturating cast.
    if d.is_finite()
        && d.fract() == 0.0
        && d >= i64::MIN as f64
        && d < 9_223_372_036_854_775_808.0
    {
        Some(d as i64)
    } else {
        None
    }
}
