//! The row store of the test-only `RefusingStorage`: refuses a row read or write on an undeclared table.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex};

use persistence_kit::{
    OrderClause, RowHandle, RowStore, StorageError, StoragePredicate, StorageResult, StorageRow, TypedValue,
};

use super::support::UNDECLARED;

// ── Refusing storage ───────────────────────────────────────────────────────

/// The table names registered on one `RefusingStorage` instance, shared with the row
/// stores it hands out.
pub(super) type Declared = Arc<Mutex<BTreeSet<String>>>;

/// `Ok` when `table` was declared on the wrapper; otherwise the refusal PersistenceKit
/// push 2 will raise, carrying `UNDECLARED` and the table name.
fn check_declared(declared: &Declared, table: &str) -> StorageResult<()> {
    if declared.lock().expect("declared tables").contains(table) {
        return Ok(());
    }
    Err(StorageError::BackendError {
        underlying: format!("{UNDECLARED}: row access on undeclared table {table}"),
    })
}

/// A RowStore that forwards every call to a real one after checking that the table
/// was declared on the owning `RefusingStorage`.
pub(super) struct RefusingRowStore {
    pub(super) inner: Arc<dyn RowStore>,
    pub(super) declared: Declared,
}

impl RowStore for RefusingRowStore {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        check_declared(&self.declared, table)?;
        self.inner.insert(table, values)
    }
    fn upsert(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        check_declared(&self.declared, table)?;
        self.inner.upsert(table, values, conflict_columns)
    }
    fn update(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        predicate: &StoragePredicate,
    ) -> StorageResult<usize> {
        check_declared(&self.declared, table)?;
        self.inner.update(table, values, predicate)
    }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        check_declared(&self.declared, table)?;
        self.inner.delete(table, predicate)
    }
    fn insert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        check_declared(&self.declared, table)?;
        self.inner.insert_sync(table, values)
    }
    fn upsert_sync(
        &self,
        table: &str,
        values: BTreeMap<String, TypedValue>,
        conflict_columns: &[String],
    ) -> StorageResult<RowHandle> {
        check_declared(&self.declared, table)?;
        self.inner.upsert_sync(table, values, conflict_columns)
    }
    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        check_declared(&self.declared, table)?;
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
        check_declared(&self.declared, table)?;
        self.inner.query(table, predicate, order_by, limit, offset)
    }
    // Forwarded to the backend's own projected read (not the trait default), as the
    // production path reaches it.
    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        check_declared(&self.declared, table)?;
        self.inner.query_projected(table, columns, predicate, order_by, limit, offset)
    }
    fn query_projected_skip_corrupt(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        check_declared(&self.declared, table)?;
        self.inner
            .query_projected_skip_corrupt(table, columns, predicate, order_by, limit, offset)
    }
    fn query_skip_corrupt(
        &self,
        table: &str,
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<(Vec<StorageRow>, usize)> {
        check_declared(&self.declared, table)?;
        self.inner.query_skip_corrupt(table, predicate, order_by, limit, offset)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        check_declared(&self.declared, table)?;
        self.inner.count(table, predicate)
    }
}
