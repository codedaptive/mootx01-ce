//! `in_list_chunks`: split a value list into `IN (...)`-sized runs.

use super::IN_LIST_CHUNK_SIZE;
use crate::types::TypedValue;

/// Split `values` into runs of at most [`IN_LIST_CHUNK_SIZE`], in order.
/// An empty list yields no chunks (no statement is needed for it).
pub fn in_list_chunks(values: &[TypedValue]) -> std::slice::Chunks<'_, TypedValue> {
    values.chunks(IN_LIST_CHUNK_SIZE)
}
