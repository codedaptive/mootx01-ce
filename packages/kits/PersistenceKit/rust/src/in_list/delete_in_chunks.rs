//! `delete_in_chunks`: a chunked delete over a long `IN (...)` list.

use super::chunk_predicate::chunk_predicate;
use super::in_list_chunks::in_list_chunks;
use crate::error::StorageResult;
use crate::predicate::StoragePredicate;
use crate::row_store::RowStore;
use crate::types::{Column, TypedValue};

/// Delete every row whose `column` is one of `values` (and that satisfies
/// `extra`), one statement per chunk; returns the total rows deleted.
/// `values` must be distinct, as for [`query_in_chunks`](super::query_in_chunks).
pub fn delete_in_chunks(
    store: &dyn RowStore,
    table: &str,
    column: &Column,
    values: &[TypedValue],
    extra: Option<&StoragePredicate>,
) -> StorageResult<usize> {
    let mut deleted = 0;
    for chunk in in_list_chunks(values) {
        let predicate = chunk_predicate(column, chunk, extra);
        deleted += store.delete(table, &predicate)?;
    }
    Ok(deleted)
}
