//! evaluate_predicate: whether a predicate selects a row.

use super::evaluate_predicate_3v::evaluate_predicate_3v;
use crate::predicate::StoragePredicate;
use crate::types::TypedValue;
use std::collections::BTreeMap;

/// Whether `predicate` selects `row`: its result under SQLite three-valued
/// logic (`evaluate_predicate_3v`) is TRUE. An UNKNOWN at the top, as for a
/// NULL compared with anything, is no match, as a SQL `WHERE` treats it.
pub(super) fn evaluate_predicate(predicate: &StoragePredicate, row: &BTreeMap<String, TypedValue>) -> bool {
    evaluate_predicate_3v(predicate, row) == Some(true)
}
