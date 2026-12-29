//! `chunk_predicate`: the predicate one chunked statement runs.

use crate::predicate::StoragePredicate;
use crate::types::{Column, TypedValue};

/// Build the predicate for one chunk: `column IN chunk`, AND-ed with `extra`
/// when the caller supplies one.
pub(super) fn chunk_predicate(
    column: &Column,
    chunk: &[TypedValue],
    extra: Option<&StoragePredicate>,
) -> StoragePredicate {
    let in_list = StoragePredicate::In(column.clone(), chunk.to_vec());
    match extra {
        Some(extra) => StoragePredicate::And(vec![extra.clone(), in_list]),
        None => in_list,
    }
}
