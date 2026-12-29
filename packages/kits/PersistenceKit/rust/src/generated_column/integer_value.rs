//! `integer_value`: the integer reading of a `TypedValue` the InMemory evaluator uses.

use crate::types::TypedValue;

/// Extract an integer from an integer-family TypedValue. Other
/// variants and absent columns return 0 — the sentinel for a missing
/// or non-integer value in the InMemory evaluator.
pub fn integer_value(value: Option<&TypedValue>) -> i64 {
    match value {
        Some(TypedValue::Int(i)) | Some(TypedValue::Bitmap(i)) => *i,
        Some(TypedValue::Bool(b)) if *b => 1,
        Some(TypedValue::Hlc(h)) => h.packed() as i64,
        _ => 0,
    }
}
