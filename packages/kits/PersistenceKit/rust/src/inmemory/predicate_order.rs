//! predicate_order: scalar predicate order over typed values.

use super::compare_typed_values::compare_typed_values;
use super::predicate_numeric_order::predicate_numeric_order;
use crate::types::TypedValue;

/// Scalar predicate order without extending numeric coercion into arrays.
pub(super) fn predicate_order(a: &TypedValue, b: &TypedValue) -> Option<std::cmp::Ordering> {
    predicate_numeric_order(a, b).or_else(|| compare_typed_values(a, b))
}
