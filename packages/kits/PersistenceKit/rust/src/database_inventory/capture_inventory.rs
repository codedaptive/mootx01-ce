//! capture_inventory: the inventory of each named table, in name order.

use super::{canonical_row_encoding, TableInventory};
use crate::error::StorageResult;
use crate::layout_signature::{fnv1a64_fold, FNV1A64_OFFSET_BASIS};
use crate::storage::Storage;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Capture the inventory of every table named in `tables`, in name order.
///
/// Missing tables surface the backend's table-not-found error — callers
/// enumerating a declared schema should only pass declared tables.
/// `excluding_columns` names per-table columns to EXCLUDE from the fold
/// (e.g. a nondeterministic `created_at` audit stamp); excluded columns
/// still count toward row presence via the row count.
pub fn capture_inventory(
    storage: &Arc<dyn Storage>,
    tables: &[&str],
    excluding_columns: &BTreeMap<String, BTreeSet<String>>,
) -> StorageResult<Vec<TableInventory>> {
    let mut names: Vec<&str> = tables.to_vec();
    names.sort_unstable();
    let row_store = storage.row_store();
    let mut out = Vec::with_capacity(names.len());
    for table in names {
        let rows = row_store.query(table, None, &[], None, None)?;
        let empty = BTreeSet::new();
        let excluded = excluding_columns.get(table).unwrap_or(&empty);
        let mut combined: u64 = 0;
        for row in &rows {
            let encoded = canonical_row_encoding(row, excluded);
            let row_hash = fnv1a64_fold(encoded.as_bytes(), FNV1A64_OFFSET_BASIS);
            combined = combined.wrapping_add(row_hash);
        }
        out.push(TableInventory {
            table: table.to_string(),
            row_count: rows.len(),
            content_fold: format!("{combined:016x}"),
        });
    }
    Ok(out)
}
