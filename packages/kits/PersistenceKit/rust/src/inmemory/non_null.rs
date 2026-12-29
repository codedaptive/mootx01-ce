//! non_null: the SQL-NULL-aware column read the predicate evaluator uses.

use crate::types::TypedValue;
use std::collections::BTreeMap;

/// The non-null value `row` holds in `column`, or `None` when the column is
/// absent or holds `Null`: both are SQL NULL to the predicate evaluator.
pub(super) fn non_null<'a>(row: &'a BTreeMap<String, TypedValue>, column: &str) -> Option<&'a TypedValue> {
    row.get(column).filter(|v| !matches!(v, TypedValue::Null))
}
