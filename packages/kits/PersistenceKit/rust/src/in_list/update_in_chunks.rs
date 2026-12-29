//! `update_in_chunks`: a chunked update over a long `IN (...)` list.

use super::chunk_predicate::chunk_predicate;
use super::in_list_chunks::in_list_chunks;
use crate::error::StorageResult;
use crate::predicate::StoragePredicate;
use crate::row_store::RowStore;
use crate::types::{Column, TypedValue};
use std::collections::BTreeMap;

/// Update every row whose `column` is one of `values` (and that satisfies
/// `extra`), one statement per chunk; returns the total rows updated.
/// `values` must be distinct, as for [`query_in_chunks`](super::query_in_chunks).
pub fn update_in_chunks(
    store: &dyn RowStore,
    table: &str,
    set: &BTreeMap<String, TypedValue>,
    column: &Column,
    values: &[TypedValue],
    extra: Option<&StoragePredicate>,
) -> StorageResult<usize> {
    let mut updated = 0;
    for chunk in in_list_chunks(values) {
        let predicate = chunk_predicate(column, chunk, extra);
        updated += store.update(table, set.clone(), &predicate)?;
    }
    Ok(updated)
}
