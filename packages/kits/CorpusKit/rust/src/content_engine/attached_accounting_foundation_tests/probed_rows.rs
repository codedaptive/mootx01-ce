// probed_rows.rs: `ProbedRows`, the root row handle the probe admits or refuses reads on.

use persistence_kit::{
    OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue,
};
use std::collections::BTreeMap;
use std::sync::Arc;
use super::root_probe::RootProbe;

pub(super) struct ProbedRows {
    pub(super) inner: Arc<dyn RowStore>,
    pub(super) probe: Arc<RootProbe>,
}

impl RowStore for ProbedRows {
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
        self.probe.admit_read(table)?;
        match self.probe.canned_rows(table) {
            Some(rows) => Ok(rows),
            None => self.inner.query(table, predicate, order_by, limit, offset),
        }
    }

    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.probe.admit_read(table)?;
        match self.probe.canned_rows(table) {
            Some(rows) => Ok(rows),
            None => self
                .inner
                .query_projected(table, columns, predicate, order_by, limit, offset),
        }
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.probe.admit_read(table)?;
        self.inner.count(table, predicate)
    }
}
