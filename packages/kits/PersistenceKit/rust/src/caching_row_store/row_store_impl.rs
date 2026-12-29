//! `RowStore` for `CachingRowStore`: writes evict, keyed reads go through the hot tier.

use super::extract_key::extract_key;
use super::CachingRowStore;
use crate::error::StorageResult;
use crate::predicate::{OrderClause, StoragePredicate};
use crate::row_store::RowStore;
use crate::types::{RowHandle, StorageRow, TypedValue};
use std::collections::BTreeMap;
use substrate_types::AsOfCoordinate;

impl RowStore for CachingRowStore {
    fn insert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
    ) -> StorageResult<RowHandle> {
        let handle = self.backing.insert(table, values)?;
        if self.config.enabled {
            self.invalidate_parent_chain(table, handle.key);
        }
        Ok(handle)
    }

    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        let handle = self.backing.upsert(table, values, conflict_columns)?;
        if self.config.enabled {
            self.state.lock().unwrap().evict_present(&handle);
            self.invalidate_parent_chain(table, handle.key);
        }
        Ok(handle)
    }

    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        let count = self.backing.update(table, values, predicate)?;
        if self.config.enabled && count > 0 {
            if let Some(key) = extract_key(Some(predicate)) {
                self.state.lock().unwrap().evict_present(&RowHandle::new(table, key));
                self.invalidate_parent_chain(table, key);
            } else {
                self.state.lock().unwrap().evict_all_present_for_table(table);
            }
        }
        Ok(count)
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        let count = self.backing.delete(table, predicate)?;
        if self.config.enabled && count > 0 {
            if let Some(key) = extract_key(Some(predicate)) {
                self.state.lock().unwrap().evict_present(&RowHandle::new(table, key));
                self.invalidate_parent_chain(table, key);
            } else {
                self.state.lock().unwrap().evict_all_present_for_table(table);
            }
        }
        Ok(count)
    }

    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.temporal_query(table, predicate, order_by, limit, offset, AsOfCoordinate::Present)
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
    /// unchanged so its projection runs (a projected read decodes only the
    /// named columns, so an undecodable unselected cell never aborts it). The
    /// trait default would run the full `query` through the hot tier and abort
    /// on that cell. The narrowed result is never admitted to the hot tier and
    /// no cached row answers it: a row missing columns must not stand as the
    /// full row for its key (`temporal_query` admits single-row keyed results,
    /// so this path bypasses it). An empty `columns` slice forwards unchanged;
    /// the backing store reads full rows for that slice.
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
    /// runs (SQLite and PostgreSQL skip one unreadable row and return the
    /// rest). Without this override the trait default would run here and drop
    /// the whole scan on one unreadable row. The result is never admitted to
    /// the hot tier and no cached row answers it: a skip-corrupt result can be
    /// missing rows, so it must not stand as the complete answer for a key.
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

    fn query_as_of(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
        as_of: Option<AsOfCoordinate>,
    ) -> StorageResult<Vec<StorageRow>> {
        let coordinate = as_of.unwrap_or(AsOfCoordinate::Present);
        self.temporal_query(table, predicate, order_by, limit, offset, coordinate)
    }
}
