//! FaultingRowStore: a forwarding RowStore that injects the armed fault into `query` (and `count`).

use super::FaultCell;
use crate::error::StorageResult;
use crate::predicate::{OrderClause, StoragePredicate};
use crate::row_store::RowStore;
use crate::types::{RowHandle, StorageRow, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;

/// A forwarding `RowStore` that injects a fault into `query` for the target
/// table while armed, and into `count` when the cell was built with
/// `FaultCell::for_table_including_count`.
///
/// All write operations are forwarded unchanged.
pub struct FaultingRowStore {
    inner: Arc<dyn RowStore>,
    cell: FaultCell,
}

impl FaultingRowStore {
    pub(super) fn new(inner: Arc<dyn RowStore>, cell: FaultCell) -> Self {
        FaultingRowStore { inner, cell }
    }
}

impl RowStore for FaultingRowStore {
    fn insert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
    ) -> StorageResult<RowHandle> {
        self.inner.insert(table, values)
    }

    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        self.inner.upsert(table, values, conflict_columns)
    }

    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        self.inner.update(table, values, predicate)
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.delete(table, predicate)
    }

    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        // Intercept for the armed table; forward every other table.
        if let Some(err) = self.cell.try_fire(table) {
            return Err(err);
        }
        self.inner.query(table, predicate, order_by, limit, offset)
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        // Only a cell built with `for_table_including_count` faults counts.
        if self.cell.counts_fault() {
            if let Some(err) = self.cell.try_fire(table) {
                return Err(err);
            }
        }
        self.inner.count(table, predicate)
    }

    fn count_grouped(
        &self,
        table: &str,
        group_by: &crate::GroupKey,
        predicate: Option<&StoragePredicate>,
    ) -> StorageResult<Vec<crate::RowGroupCount>> {
        self.inner.count_grouped(table, group_by, predicate)
    }
}
