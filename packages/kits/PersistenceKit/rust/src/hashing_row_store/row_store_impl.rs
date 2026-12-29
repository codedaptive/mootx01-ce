//! `RowStore` for `HashingRowStore`. Over 150 lines on purpose: one trait impl block, which cannot be split across files.

use super::HashingRowStore;
use crate::error::StorageResult;
use crate::predicate::{OrderClause, StoragePredicate};
use crate::row_store::RowStore;
use crate::types::{RowHandle, StorageRow, TypedValue};
use std::collections::BTreeMap;

// Hash computation is synchronous with the write: the hash is computed
// BEFORE the row is committed, then merged into the values map as a
// `content_hash` column. The backing store receives the augmented values
// in a single write — no window between row commit and hash storage.
impl RowStore for HashingRowStore {
    fn insert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
    ) -> StorageResult<RowHandle> {
        let (augmented, hash_result) = self.augment_with_hash(table, values);
        let handle = self.backing.insert(table, augmented)?;
        if let Some(result) = &hash_result {
            self.emit_dirty_chain(table, result);
        }
        Ok(handle)
    }

    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        // For hashable tables, detect whether this upsert will hit an existing
        // row (update path) or insert a new row. If it's an update, hash the
        // full committed row (current columns merged with incoming values) rather
        // than just the incoming values map, which omits unchanged columns.
        if self.config.hashable_tables.contains(table) {
            if let Some(first_col) = conflict_columns.first() {
                if let Some(TypedValue::Uuid(row_key)) = values.get(first_col) {
                    let row_key = *row_key;
                    // Point-lookup for existing row.
                    let existing = self.backing.query(
                        table,
                        Some(&StoragePredicate::Eq(
                            crate::Column { table: table.to_string(), name: first_col.clone() },
                            TypedValue::Uuid(row_key),
                        )),
                        &[],
                        None,
                        None,
                    )?;
                    if let Some(current_row) = existing.into_iter().next() {
                        // Upsert resolves to an update: merge incoming values over current.
                        let mut merged = current_row.values;
                        for (col, v) in values.iter() {
                            merged.insert(col.clone(), v.clone());
                        }
                        let (augmented, hash_result) =
                            self.augment_with_hash_for_known_key(table, row_key, merged);
                        let handle = self.backing.upsert(table, augmented, conflict_columns)?;
                        if let Some(result) = &hash_result {
                            self.emit_dirty_chain(table, result);
                        }
                        return Ok(handle);
                    }
                }
            }
        }
        // Insert path (no existing row) or non-hashable table: incoming values
        // IS the full row, so the existing augment logic is correct.
        let (augmented, hash_result) = self.augment_with_hash(table, values);
        let handle = self.backing.upsert(table, augmented, conflict_columns)?;
        if let Some(result) = &hash_result {
            self.emit_dirty_chain(table, result);
        }
        Ok(handle)
    }

    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        // For hashable tables with a single-row UUID predicate, hash the full
        // committed row (current columns merged with the SET values) rather than
        // just the partial SET-column map. Without pre-reading,
        // the hash omits all unchanged columns, producing a hash for a partial
        // row that diverges from the actual committed row state.
        if self.config.hashable_tables.contains(table) {
            if let Some(row_key) = Self::extract_single_row_key(predicate) {
                let existing = self.backing.query(table, Some(predicate), &[], None, None)?;
                if let Some(current_row) = existing.into_iter().next() {
                    let mut merged = current_row.values;
                    for (col, v) in values.iter() {
                        merged.insert(col.clone(), v.clone());
                    }
                    let (augmented, hash_result) =
                        self.augment_with_hash_for_known_key(table, row_key, merged);
                    let count = self.backing.update(table, augmented, predicate)?;
                    if count > 0 {
                        if let Some(result) = &hash_result {
                            self.emit_dirty_chain(table, result);
                        }
                    }
                    return Ok(count);
                }
            }
        }
        // Non-hashable table or batch update (no single UUID key).
        let (augmented, hash_result) = self.augment_with_hash(table, values);
        let count = self.backing.update(table, augmented, predicate)?;
        // For single-row updates via UUID predicate, emit dirty-chain.
        // Batch updates skip the event — the consuming kit re-hashes.
        if count > 0 {
            if let Some(result) = &hash_result {
                if Self::extract_single_row_key(predicate).is_some() {
                    self.emit_dirty_chain(table, result);
                }
            }
        }
        Ok(count)
    }

    // Read operations delegate directly to backing store.

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.backing.delete(table, predicate)
    }

    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.backing.query(table, predicate, order_by, limit, offset)
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.backing.count(table, predicate)
    }

    fn count_grouped(
        &self,
        table: &str,
        group_by: &crate::GroupKey,
        predicate: Option<&StoragePredicate>,
    ) -> StorageResult<Vec<crate::RowGroupCount>> {
        self.backing.count_grouped(table, group_by, predicate)
    }

    /// Projected read: forwarded to the backing store with the columns
    /// unchanged so its projection runs, instead of the trait default, which
    /// runs the full `query` and aborts on an undecodable unselected cell. Like
    /// `query`, reads add no hash processing; hashes are computed on writes.
    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.backing.query_projected(table, columns, predicate, order_by, limit, offset)
    }

    /// Lenient corpus scan: forwarded to the backing store so its per-row skip
    /// runs instead of the trait default, which drops the whole scan on one
    /// unreadable row.
    fn query_skip_corrupt(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.backing.query_skip_corrupt(table, predicate, order_by, limit, offset)
    }

    /// Projected lenient scan, forwarded for the same reason as
    /// `query_skip_corrupt`: the trait default would drop the whole scan on
    /// one unreadable row.
    fn query_projected_skip_corrupt(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.backing.query_projected_skip_corrupt(table, columns, predicate, order_by, limit, offset)
    }
}
