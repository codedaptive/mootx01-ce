//! The guarded outer row and blob handles of BlockHandleOnlyStorage, and the error a refused write returns.

use crate::error::{StorageError, StorageResult};
use crate::predicate::{OrderClause, StoragePredicate};
use crate::row_store::RowStore;
use crate::types::{RowHandle, StorageRow, TypedValue};
use std::collections::BTreeMap;
use std::sync::Arc;

/// The error a refused outer-handle write returns.
fn outer_handle_write_inside_block(target: &str) -> StorageError {
    StorageError::TransactionConflict {
        detail: format!("outer-handle write to {target} inside an open block"),
    }
}

pub(super) struct OuterGuard(pub(super) Arc<std::sync::atomic::AtomicUsize>);

impl OuterGuard {
    fn refuse_inside_block(&self, target: &str) -> StorageResult<()> {
        if self.0.load(std::sync::atomic::Ordering::SeqCst) > 0 {
            return Err(outer_handle_write_inside_block(target));
        }
        Ok(())
    }
}

pub(super) struct OuterRows {
    pub(super) inner: Arc<dyn RowStore>,
    pub(super) guard: OuterGuard,
}

impl RowStore for OuterRows {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.guard.refuse_inside_block(table)?;
        self.inner.insert(table, values)
    }
    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        self.guard.refuse_inside_block(table)?;
        self.inner.upsert(table, values, conflict_columns)
    }
    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        self.guard.refuse_inside_block(table)?;
        self.inner.update(table, values, predicate)
    }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.guard.refuse_inside_block(table)?;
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
    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.inner.query_projected(table, columns, predicate, order_by, limit, offset)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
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

pub(super) struct OuterBlobs {
    pub(super) inner: Arc<dyn crate::blob_store::BlobStore>,
    pub(super) guard: OuterGuard,
}

impl crate::blob_store::BlobStore for OuterBlobs {
    fn put(&self, key: &str, bytes: &[u8]) -> StorageResult<()> {
        self.guard.refuse_inside_block(key)?;
        self.inner.put(key, bytes)
    }
    fn get(&self, key: &str) -> StorageResult<Option<Vec<u8>>> {
        self.inner.get(key)
    }
    fn delete(&self, key: &str) -> StorageResult<()> {
        self.guard.refuse_inside_block(key)?;
        self.inner.delete(key)
    }
    fn exists(&self, key: &str) -> StorageResult<bool> {
        self.inner.exists(key)
    }
    fn size(&self, key: &str) -> StorageResult<Option<usize>> {
        self.inner.size(key)
    }
    fn list_keys(&self) -> StorageResult<Vec<String>> {
        self.inner.list_keys()
    }
}
