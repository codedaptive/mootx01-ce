//! The test-only `RefusingStorage`, which refuses row access on tables not declared on it.

use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};

use persistence_kit::{
    AuditLog, BlobStore, EstateConfiguration, IsolationLevel, RowStore, SchemaDeclaration, SchemaKitRenameOutcome,
    SchemaLedgerVersion, Storage, StorageObserver, StorageResult, StorageTransaction,
};

use super::refusing_row_store::{Declared, RefusingRowStore};

/// A transaction whose row store refuses undeclared tables like the wrapper's own.
struct RefusingTransaction<'a> {
    inner: &'a dyn StorageTransaction,
    declared: Declared,
}

impl StorageTransaction for RefusingTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(RefusingRowStore { inner: self.inner.row_store(), declared: Arc::clone(&self.declared) })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> {
        self.inner.blob_store()
    }
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        self.inner.audit_log()
    }
}

/// Test-only Storage that forwards everything to an inner `SqliteStorage`, records the
/// tables of every declaration registered through its `open`, `migrate` or
/// `open_existing`, and refuses any row read, write, query or count on a table it has
/// not recorded. This is the rule PersistenceKit push 2 enforces in the backend.
/// `table_exists`, `open_existing` and `schema_ledger_version_for` are forwarded: their
/// trait defaults return `FeatureGated`.
pub(super) struct RefusingStorage {
    inner: Arc<dyn Storage>,
    declared: Declared,
}

impl RefusingStorage {
    /// Wrap `inner`, with no table declared yet.
    pub(super) fn wrap(inner: Arc<dyn Storage>) -> Arc<dyn Storage> {
        Arc::new(Self { inner, declared: Arc::new(Mutex::new(BTreeSet::new())) })
    }

    /// Record `schema`'s tables once its registration on the inner storage succeeded.
    fn record(&self, schema: &SchemaDeclaration, result: StorageResult<()>) -> StorageResult<()> {
        if result.is_ok() {
            let mut declared = self.declared.lock().expect("declared tables");
            declared.extend(schema.tables.iter().map(|table| table.name.clone()));
        }
        result
    }
}

impl Storage for RefusingStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(RefusingRowStore { inner: self.inner.row_store(), declared: Arc::clone(&self.declared) })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> {
        self.inner.blob_store()
    }
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        self.inner.audit_log()
    }
    fn observer(&self) -> Arc<dyn StorageObserver> {
        self.inner.observer()
    }
    fn encryption_pending(&self) -> bool {
        self.inner.encryption_pending()
    }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.record(schema, self.inner.open(schema))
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
    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion> {
        self.inner.schema_ledger_version_for(kit_id)
    }
    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        self.inner.table_exists(name)
    }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.record(schema, self.inner.open_existing(schema))
    }
    fn rename_schema_kit(&self, old_kit_id: &str, new_kit_id: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old_kit_id, new_kit_id)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.record(schema, self.inner.migrate(schema))
    }
    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        let declared = Arc::clone(&self.declared);
        self.inner.transaction(isolation, &mut |tx| {
            block(&RefusingTransaction { inner: tx, declared: Arc::clone(&declared) })
        })
    }
    fn with_bulk_writes(&self, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.inner.with_bulk_writes(block)
    }
    fn with_deferred_checkpoints(
        &self,
        wal_pages: i64,
        block: &mut dyn FnMut() -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.inner.with_deferred_checkpoints(wal_pages, block)
    }
}
