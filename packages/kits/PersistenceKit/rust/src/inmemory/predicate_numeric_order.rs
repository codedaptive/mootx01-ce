//! predicate_numeric_order: exact scalar numeric order across Int and Float.

use crate::types::TypedValue;

/// Exact scalar numeric order for the row and dataset predicates, not their
/// total sort or nested arrays. Equal Int and Float values compare equal;
/// nonnumeric pairs and NaN return `None`. Callers handle scalar NaN as UNKNOWN
/// before falling back to their own nonnumeric comparison.
pub(crate) fn predicate_numeric_order(
    a: &TypedValue,
    b: &TypedValue,
) -> Option<std::cmp::Ordering> {
    match (a, b) {
        (TypedValue::Int(x), TypedValue::Int(y)) => Some(x.cmp(y)),
        (TypedValue::Float(x), TypedValue::Float(y)) => x.partial_cmp(y),
        (TypedValue::Int(i), TypedValue::Float(r)) => predicate_int_float_order(*i, *r),
        (TypedValue::Float(r), TypedValue::Int(i)) => {
            predicate_int_float_order(*i, *r).map(std::cmp::Ordering::reverse)
        }
        _ => None,
    }
}

/// SQLite's INTEGER/REAL comparison: compare the integer with the truncated
/// real first so integers beyond 2^53 retain their low bits. Only an equal
/// truncation needs the float comparison to resolve a fractional remainder.
fn predicate_int_float_order(i: i64, r: f64) -> Option<std::cmp::Ordering> {
    use std::cmp::Ordering;
    if r.is_nan() {
        return None;
    }
    // -2^63 is i64::MIN exactly; +2^63 is just outside i64. These bounds also
    // order infinities and ensure the truncating cast is in range.
    if r < -9_223_372_036_854_775_808.0 {
        return Some(Ordering::Greater);
    }
    if r >= 9_223_372_036_854_775_808.0 {
        return Some(Ordering::Less);
    }
    match i.cmp(&(r as i64)) {
        Ordering::Equal => (i as f64).partial_cmp(&r),
        order => Some(order),
    }
}
