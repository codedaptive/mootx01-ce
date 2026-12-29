// delete_recorder.rs: `DeleteRecorder`, a row handle that records each delete's table and can fail one.

use persistence_kit::{
    OrderClause, RowHandle, RowStore, StorageError, StoragePredicate, StorageResult, StorageRow,
    TypedValue,
};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

/// Forwards every call and records the table of each delete, in order. A delete on
/// `fail_on` records itself and then fails, so no later delete is ever reached.
pub(super) struct DeleteRecorder {
    pub(super) inner: Arc<dyn RowStore>,
    pub(super) deletes: Arc<Mutex<Vec<String>>>,
    pub(super) fail_on: Option<String>,
}

impl RowStore for DeleteRecorder {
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
        self.deletes.lock().unwrap().push(table.to_string());
        if self.fail_on.as_deref() == Some(table) {
            return Err(StorageError::BackendUnavailable {
                reason: format!("injected delete fault on {table}"),
            });
        }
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
        self.inner.query(table, predicate, order_by, limit, offset)
    }

    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.inner.count(table, predicate)
    }
}
