//! stored_eq: stored equality for upsert conflicts and nonnumeric predicates.

use crate::types::TypedValue;

/// Stored equality for upsert conflicts and the nonnumeric `Eq`, `Neq` and
/// `In` predicates. A `Uuid` and a `Text` are equal when the text is the uuid's
/// uppercase hyphenated form, as both SQLite ports store a `Uuid`. Every
/// other pair uses `TypedValue`'s derived `PartialEq`: equal only within one
/// variant, including inside arrays. Upsert applies this to any two present
/// values, so a written NULL conflicts with a stored NULL and `Int(1)` does
/// not conflict with `Float(1.0)`. Scalar predicate numerics use
/// `predicate_numeric_order` instead; a NULL or scalar NaN side is UNKNOWN
/// there.
pub(super) fn stored_eq(a: &TypedValue, b: &TypedValue) -> bool {
    match (a, b) {
        (TypedValue::Uuid(u), TypedValue::Text(s)) | (TypedValue::Text(s), TypedValue::Uuid(u)) => {
            *s == u.to_string().to_uppercase()
        }
        _ => a == b,
    }
}
