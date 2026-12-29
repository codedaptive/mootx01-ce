// tap_rows.rs: `TapRows`, a row handle that logs each operation through the tap.

use persistence_kit::{
    OrderClause, RowHandle, RowStore, StoragePredicate, StorageResult, StorageRow, TypedValue,
};
use std::collections::BTreeMap;
use std::sync::Arc;
use super::tap::{delete_fault, Tap};

/// A row handle that logs each operation through the tap and forwards it to `inner`.
/// `outer` marks the storage's own handle, the one the refusal applies to.
pub(super) struct TapRows {
    pub(super) inner: Arc<dyn RowStore>,
    pub(super) tap: Arc<Tap>,
    pub(super) outer: bool,
}

impl RowStore for TapRows {
    /// Logs and admits the insert, then forwards it.
    fn insert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
    ) -> StorageResult<RowHandle> {
        self.tap.admit(self.outer, format!("insert {table}"))?;
        self.inner.insert(table, values)
    }

    /// Logs and admits the upsert, then forwards it.
    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        self.tap.admit(self.outer, format!("upsert {table}"))?;
        self.inner.upsert(table, values, conflict_columns)
    }

    /// Logs and admits the update, then forwards it.
    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        self.tap.admit(self.outer, format!("update {table}"))?;
        self.inner.update(table, values, predicate)
    }

    /// Logs and admits the delete, fails it when `table` carries the delete fault, else forwards it.
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.tap.admit(self.outer, format!("delete {table}"))?;
        if self.tap.fail_delete.lock().unwrap().as_deref() == Some(table) {
            return Err(delete_fault(table));
        }
        self.inner.delete(table, predicate)
    }

    /// Logs and admits the read, forwards it, and applies the returned-column rewrite.
    fn query(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.tap.admit_read(self.outer, "read", table)?;
        let rows = self.inner.query(table, predicate, order_by, limit, offset)?;
        Ok(self.tap.rewrite(table, rows))
    }

    /// Logs and admits the count, then forwards it.
    fn count(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
    ) -> StorageResult<usize> {
        self.tap.admit_read(self.outer, "count", table)?;
        self.inner.count(table, predicate)
    }
}
