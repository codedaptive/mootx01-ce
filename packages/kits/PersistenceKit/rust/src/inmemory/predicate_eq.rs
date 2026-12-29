//! predicate_eq: scalar predicate equality over typed values.

use super::predicate_numeric_order::predicate_numeric_order;
use super::stored_eq::stored_eq;
use crate::types::TypedValue;

/// Scalar predicate equality; stored equality still governs nonnumeric values,
/// including array elements and the Uuid/Text storage equivalence.
pub(super) fn predicate_eq(a: &TypedValue, b: &TypedValue) -> bool {
    predicate_numeric_order(a, b)
        .map(|order| order == std::cmp::Ordering::Equal)
        .unwrap_or_else(|| stored_eq(a, b))
}
