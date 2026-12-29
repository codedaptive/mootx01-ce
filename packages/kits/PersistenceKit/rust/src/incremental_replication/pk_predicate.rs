//! Predicate builder: select a row by its exact primary-key values.

use crate::predicate::StoragePredicate;
use crate::types::{Column, TypedValue};
use std::collections::BTreeMap;

/// Build a predicate selecting a row by its exact primary-key values.
/// Multiple PK columns are combined with And.
pub(super) fn pk_predicate(pk_values: &BTreeMap<String, TypedValue>, table: &str) -> StoragePredicate {
    let clauses: Vec<StoragePredicate> = pk_values
        .iter()
        .map(|(col, val)| {
            StoragePredicate::Eq(
                Column::new(table.to_string(), col.clone()),
                val.clone(),
            )
        })
        .collect();

    match clauses.len() {
        0 => StoragePredicate::IsTrue,
        1 => clauses.into_iter().next().unwrap(),
        _ => StoragePredicate::And(clauses),
    }
}
