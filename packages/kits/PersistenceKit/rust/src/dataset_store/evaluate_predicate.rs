//! The InMemory dataset predicate evaluator, under SQLite three-valued logic.

use std::collections::BTreeMap;
use super::predicate_compare::{dataset_compare_non_null, dataset_non_null, dataset_predicate_eq, dataset_predicate_less};
use crate::inmemory::{predicate_comparison_null, sqlite_integer_cast};
use crate::predicate::{like_matches, StoragePredicate};
use crate::types::TypedValue;

/// Whether `pred` selects `row`: its result under SQLite three-valued logic
/// (`inmemory_evaluate_predicate_3v`) is TRUE. An UNKNOWN at the top, as for
/// a NULL compared with anything, is no match, as a SQL `WHERE` treats it.
pub(super) fn inmemory_evaluate_predicate(
    pred: &StoragePredicate,
    row: &BTreeMap<String, TypedValue>,
) -> bool {
    inmemory_evaluate_predicate_3v(pred, row) == Some(true)
}

fn inmemory_evaluate_predicate_3v(
    pred: &StoragePredicate,
    row: &BTreeMap<String, TypedValue>,
) -> Option<bool> {
    use StoragePredicate::*;
    match pred {
        IsTrue => Some(true),
        IsFalse => Some(false),
        // The literal wrapper changes only how SQL backends render the values.
        Literal(inner) => inmemory_evaluate_predicate_3v(inner, row),
        And(preds) => {
            let mut unknown = false;
            for p in preds {
                match inmemory_evaluate_predicate_3v(p, row) {
                    Some(false) => return Some(false),
                    None => unknown = true,
                    Some(true) => {}
                }
            }
            if unknown { None } else { Some(true) }
        }
        Or(preds) => {
            let mut unknown = false;
            for p in preds {
                match inmemory_evaluate_predicate_3v(p, row) {
                    Some(true) => return Some(true),
                    None => unknown = true,
                    Some(false) => {}
                }
            }
            if unknown { None } else { Some(false) }
        }
        Not(inner) => inmemory_evaluate_predicate_3v(inner, row).map(|b| !b),
        Eq(c, v) => dataset_compare_non_null(row, &c.name, v, dataset_predicate_eq),
        Neq(c, v) => dataset_compare_non_null(row, &c.name, v, |rv, v| !dataset_predicate_eq(rv, v)),
        Lt(c, v) => dataset_compare_non_null(row, &c.name, v, |rv, v| {
            dataset_predicate_less(rv, v) && !dataset_predicate_less(v, rv)
        }),
        Lte(c, v) => dataset_compare_non_null(row, &c.name, v, |rv, v| {
            dataset_predicate_eq(rv, v) || dataset_predicate_less(rv, v)
        }),
        Gt(c, v) => dataset_compare_non_null(row, &c.name, v, |rv, v| {
            dataset_predicate_less(v, rv) && !dataset_predicate_less(rv, v)
        }),
        Gte(c, v) => dataset_compare_non_null(row, &c.name, v, |rv, v| {
            dataset_predicate_eq(rv, v) || dataset_predicate_less(v, rv)
        }),
        IsNull(c) => Some(dataset_non_null(row, &c.name).is_none()),
        IsNotNull(c) => Some(dataset_non_null(row, &c.name).is_some()),
        IsText(c) => Some(dataset_non_null(row, &c.name).is_some_and(TypedValue::is_stored_as_text)),
        In(c, values) => {
            if values.is_empty() {
                return Some(false);
            }
            let rv = dataset_non_null(row, &c.name)?;
            if predicate_comparison_null(rv) {
                return None;
            }
            let mut null_member = false;
            for x in values {
                if predicate_comparison_null(x) {
                    null_member = true;
                } else if dataset_predicate_eq(rv, x) {
                    return Some(true);
                }
            }
            if null_member { None } else { Some(false) }
        }
        LikePattern(c, pattern, escape) => match dataset_non_null(row, &c.name)? {
            TypedValue::Text(text) => Some(like_matches(text, pattern, *escape)),
            _ => Some(false),
        },
        BitmaskAll { column, mask } => {
            sqlite_integer_cast(dataset_non_null(row, &column.name)?).map(|i| (i & mask) == *mask)
        }
        BitmaskAny { column, mask } => {
            sqlite_integer_cast(dataset_non_null(row, &column.name)?).map(|i| (i & mask) != 0)
        }
        BitmaskNone { column, mask } => {
            sqlite_integer_cast(dataset_non_null(row, &column.name)?).map(|i| (i & mask) == 0)
        }
        BitwiseEq { column, expected, mask } => {
            sqlite_integer_cast(dataset_non_null(row, &column.name)?).map(|i| (i & mask) == *expected)
        }
    }
}
