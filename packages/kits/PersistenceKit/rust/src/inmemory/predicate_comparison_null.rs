//! predicate_comparison_null: the values scalar comparisons and IN treat as NULL.

use crate::types::TypedValue;

/// NULL for scalar comparisons and IN only. SQLite binds NaN as NULL; keeping
/// this separate from `non_null` preserves explicit NULL, LIKE and bitmask
/// policy, and does not reinterpret NaN nested inside an array.
pub(crate) fn predicate_comparison_null(value: &TypedValue) -> bool {
    matches!(value, TypedValue::Null)
        || matches!(value, TypedValue::Float(f) if f.is_nan())
}
