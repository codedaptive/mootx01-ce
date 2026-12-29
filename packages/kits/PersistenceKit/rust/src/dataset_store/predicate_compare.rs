//! The InMemory dataset predicates' value comparisons: order, equality and the NULL test.

use std::cmp::Ordering;
use std::collections::BTreeMap;
use crate::inmemory::{predicate_comparison_null, predicate_numeric_order};
use crate::types::TypedValue;

/// `a < b` for the dataset predicates, not the total sort (I-26). Int and
/// Float use exact numeric order; Text uses byte order, Uuid its hyphenated
/// text, and Timestamp its instant. Other pairs do not order. A NULL or NaN
/// side returns false here; the evaluator makes that comparison UNKNOWN.
pub(super) fn dataset_predicate_less(a: &TypedValue, b: &TypedValue) -> bool {
    if let Some(order) = predicate_numeric_order(a, b) {
        return order == Ordering::Less;
    }
    use TypedValue::*;
    match (a, b) {
        (Text(x), Text(y)) => x < y,
        (Uuid(x), Uuid(y)) => x.to_string() < y.to_string(),
        (Timestamp(x), Timestamp(y)) => x < y,
        _ => false,
    }
}

/// Scalar dataset equality: numeric value across Int/Float, derived
/// `PartialEq` for everything else, including nested array elements.
pub(super) fn dataset_predicate_eq(a: &TypedValue, b: &TypedValue) -> bool {
    predicate_numeric_order(a, b)
        .map(|order| order == Ordering::Equal)
        .unwrap_or_else(|| a == b)
}

/// The non-null value `row` holds in `column`, or `None` when the column is
/// absent or holds `Null`: both are SQL NULL to the predicate evaluator.
pub(super) fn dataset_non_null<'a>(
    row: &'a BTreeMap<String, TypedValue>,
    column: &str,
) -> Option<&'a TypedValue> {
    row.get(column).filter(|v| !matches!(v, TypedValue::Null))
}

/// A comparison under SQLite three-valued logic: an absent column, `Null` or
/// scalar NaN on either side is UNKNOWN; otherwise apply `test`.
pub(super) fn dataset_compare_non_null(
    row: &BTreeMap<String, TypedValue>,
    column: &str,
    operand: &TypedValue,
    test: impl Fn(&TypedValue, &TypedValue) -> bool,
) -> Option<bool> {
    let rv = dataset_non_null(row, column)?;
    if predicate_comparison_null(rv) || predicate_comparison_null(operand) {
        return None;
    }
    Some(test(rv, operand))
}
