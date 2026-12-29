use persistence_kit::{
    EstateConfiguration, IsolationLevel, OrderClause, RowHandle, RowStore, SchemaDeclaration,
    SchemaKitRenameOutcome, Storage, StorageError, StorageObserver, StoragePredicate,
    StorageResult, StorageRow, StorageTransaction, TypedValue,
};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

// ── Faulting storage (T13) ─────────────────────────────────────────────────

/// The text the injected read fault carries. T13 looks for it in the error the
/// reclaim returns, so it proves the caller got the original error.
pub(super) const READ_FAULT: &str = "INJECTED_BASIS_READ_FAULT";

/// The metadata table whose reads T13 fails during the reclaim-work check.
const FAULTED_TABLE: &str = "corpus_provider_basis_meta";

/// Forwards to a real row store, with separately controlled read and delete faults.
struct FaultingRowStore {
    inner: Arc<dyn RowStore>,
    armed: Arc<AtomicBool>,
    delete_fault_table: Option<&'static str>,
}

impl FaultingRowStore {
    /// `Err` when the fault is armed and `table` is the faulted table.
    fn check_read(&self, table: &str) -> StorageResult<()> {
        if table == FAULTED_TABLE && self.armed.load(Ordering::SeqCst) {
            return Err(StorageError::BackendUnavailable { reason: READ_FAULT.into() });
        }
        Ok(())
    }
}

impl RowStore for FaultingRowStore {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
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
        if self.delete_fault_table == Some(table) {
            return Err(StorageError::BackendUnavailable { reason: "INJECTED_META_DELETE_FAULT".into() });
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
        self.check_read(table)?;
        self.inner.query(table, predicate, order_by, limit, offset)
    }
    // Forwarded to the backend's own override, as the production path does; the
    // fault check runs first so the projected read fails like the plain one.
    fn query_projected(
        &self,
        table: &str,
        columns: &[&str],
        predicate: Option<&StoragePredicate>,
        order_by: &[OrderClause],
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> StorageResult<Vec<StorageRow>> {
        self.check_read(table)?;
        self.inner.query_projected(table, columns, predicate, order_by, limit, offset)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.check_read(table)?;
        self.inner.count(table, predicate)
    }
}

/// A Storage that forwards to a real one and hands out `FaultingRowStore`s.
/// The VectorStore stays on real storage; the reclaim uses the faulting store.
pub(super) struct FaultingStorage {
    pub(super) inner: Arc<dyn Storage>,
    pub(super) armed: Arc<AtomicBool>,
    pub(super) delete_fault_table: Option<&'static str>,
}

impl Storage for FaultingStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(FaultingRowStore {
            inner: self.inner.row_store(),
            armed: Arc::clone(&self.armed),
            delete_fault_table: self.delete_fault_table,
        })
    }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> {
        self.inner.blob_store()
    }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> {
        self.inner.audit_log()
    }
    fn observer(&self) -> Arc<dyn StorageObserver> {
        self.inner.observer()
    }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open(schema)
    }
    fn close(&self) -> StorageResult<()> {
        self.inner.close()
    }
    fn current_schema_version(&self) -> StorageResult<i32> {
        self.inner.current_schema_version()
    }
    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> {
        self.inner.current_schema_version_for(kit_id)
    }
    fn rename_schema_kit(
        &self,
        old_kit_id: &str,
        new_kit_id: &str,
    ) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old_kit_id, new_kit_id)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.migrate(schema)
    }
    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.inner.transaction(isolation, block)
    }
}
