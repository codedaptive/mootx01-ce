use std::collections::BTreeMap;
use std::sync::Arc;

use persistence_kit::predicate::{OrderClause, StoragePredicate};
use persistence_kit::row_store::RowStore;
use persistence_kit::error::StorageResult;
use persistence_kit::types::{RowHandle, StorageRow, TypedValue};

use super::write_log::WriteLog;

pub(super) struct CountingRows {
    pub(super) inner: Arc<dyn RowStore>,
    pub(super) log: WriteLog,
}

impl RowStore for CountingRows {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.log.record(format!("insert:{table}"));
        self.inner.insert(table, values)
    }

    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        self.log.record(format!("upsert:{table}"));
        self.inner.upsert(table, values, conflict_columns)
    }

    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        self.log.record(format!("update:{table}"));
        self.inner.update(table, values, predicate)
    }

    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.log.record(format!("delete:{table}"));
        if self.log.refuses_delete(table) {
            return Err(persistence_kit::StorageError::InvalidQuery { detail: format!("delete fault: {table}") });
        }
        self.inner.delete(table, predicate)
    }

    fn insert_sync(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
    ) -> StorageResult<RowHandle> {
        self.log.record(format!("insert:{table}"));
        self.inner.insert_sync(table, values)
    }

    fn upsert_sync(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        self.log.record(format!("upsert:{table}"));
        self.inner.upsert_sync(table, values, conflict_columns)
    }

    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.log.record(format!("delete:{table}"));
        self.inner.delete_sync(table, predicate)
    }

    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.log.read(table);
        self.inner.query(table, predicate, order_by, limit, offset)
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
        self.log.read(table);
        self.inner.query_projected(table, columns, predicate, order_by, limit, offset)
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.log.read(table);
        self.inner.count(table, predicate)
    }
}
