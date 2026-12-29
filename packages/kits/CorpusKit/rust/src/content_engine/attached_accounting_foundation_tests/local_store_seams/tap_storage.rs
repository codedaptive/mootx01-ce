// tap_storage.rs: `TapStorage`, storage that hands out tapped row handles.

use persistence_kit::{
    AuditLog, BlobStore, EstateConfiguration, IsolationLevel, RowStore, SchemaDeclaration,
    SchemaKitRenameOutcome, SchemaLedgerVersion, Storage, StorageObserver, StorageResult,
    StorageTransaction,
};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use super::tap::Tap;
use super::tap_rows::TapRows;
use super::tap_transaction::TapTransaction;

/// Storage that hands out tapped row handles: an outer handle from `row_store` and an inner
/// handle inside each transaction. Every other call forwards to `inner`.
pub(super) struct TapStorage {
    pub(super) inner: Arc<dyn Storage>,
    pub(super) tap: Arc<Tap>,
}

impl Storage for TapStorage {
    /// Forwards to the inner storage.
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }

    /// The outer handle: the inner row store behind a tapped handle the refusal applies to.
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(TapRows {
            inner: self.inner.row_store(),
            tap: Arc::clone(&self.tap),
            outer: true,
        })
    }

    /// Forwards to the inner storage.
    fn blob_store(&self) -> Arc<dyn BlobStore> {
        self.inner.blob_store()
    }

    /// Forwards to the inner storage.
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        self.inner.audit_log()
    }

    /// Forwards to the inner storage.
    fn observer(&self) -> Arc<dyn StorageObserver> {
        self.inner.observer()
    }

    /// Forwards to the inner storage.
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open(schema)
    }

    /// Forwards to the inner storage.
    fn close(&self) -> StorageResult<()> {
        self.inner.close()
    }

    /// Forwards to the inner storage.
    fn current_schema_version(&self) -> StorageResult<i32> {
        self.inner.current_schema_version()
    }
    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> {
        self.inner.current_schema_version_for(kit_id)
    }

    /// Forwards to the inner storage.
    fn schema_ledger_version_for(
        &self,
        kit_id: &str,
    ) -> StorageResult<SchemaLedgerVersion> {
        self.inner.schema_ledger_version_for(kit_id)
    }

    /// Forwards to the inner storage.
    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        self.inner.table_exists(name)
    }

    /// Forwards to the inner storage.
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.migrate(schema)
    }

    /// Forwards to the inner storage.
    fn rename_schema_kit(
        &self,
        old_kit_id: &str,
        new_kit_id: &str,
    ) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old_kit_id, new_kit_id)
    }

    /// Counts and logs the transaction, then runs `block` in the inner storage's transaction
    /// with that transaction's row handle behind a tapped handle the refusal does not apply to.
    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.tap.transactions.fetch_add(1, Ordering::SeqCst);
        self.tap.events.lock().unwrap().push("transaction".to_string());
        self.inner.transaction(isolation, &mut |txn| {
            let tapped = TapTransaction {
                rows: Arc::new(TapRows {
                    inner: txn.row_store(),
                    tap: Arc::clone(&self.tap),
                    outer: false,
                }),
                base: txn,
            };
            block(&tapped)
        })
    }
}
