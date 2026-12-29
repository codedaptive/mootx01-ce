//! `query_in_chunks`: a chunked read over a long `IN (...)` list.

use super::chunk_predicate::chunk_predicate;
use super::in_list_chunks::in_list_chunks;
use crate::error::StorageResult;
use crate::predicate::StoragePredicate;
use crate::row_store::RowStore;
use crate::types::{Column, StorageRow, TypedValue};

/// Read every row whose `column` is one of `values` (and that satisfies
/// `extra`), one statement per chunk. Rows come back chunk by chunk; the
/// order across chunks is unspecified, so a caller that needs an order
/// sorts the merged rows itself.
///
/// `values` must be distinct: a value present in two chunks would return its
/// row twice. An empty `values` returns no rows without touching the store.
pub fn query_in_chunks(
    store: &dyn RowStore,
    table: &str,
    column: &Column,
    values: &[TypedValue],
    extra: Option<&StoragePredicate>,
) -> StorageResult<Vec<StorageRow>> {
    let mut rows = Vec::new();
    for chunk in in_list_chunks(values) {
        let predicate = chunk_predicate(column, chunk, extra);
        rows.extend(store.query(table, Some(&predicate), &[], None, None)?);
    }
    Ok(rows)
}
