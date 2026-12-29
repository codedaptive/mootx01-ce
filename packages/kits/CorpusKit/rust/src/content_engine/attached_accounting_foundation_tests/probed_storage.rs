// probed_storage.rs: `ProbedStorage`, storage whose own row handle goes through a `RootProbe`,
// and `with_probe`, which wraps an estate in one.

use persistence_kit::{
    AuditLog, BlobStore, EstateConfiguration, IsolationLevel, RowStore, SchemaDeclaration,
    SchemaKitRenameOutcome, SchemaLedgerVersion, Storage, StorageObserver, StorageResult,
    StorageTransaction,
};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use super::probed_rows::ProbedRows;
use super::root_probe::RootProbe;

struct ProbedStorage {
    pub(super) inner: Arc<dyn Storage>,
    pub(super) probe: Arc<RootProbe>,
}

impl Storage for ProbedStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }

    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(ProbedRows {
            inner: self.inner.row_store(),
            probe: Arc::clone(&self.probe),
        })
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

    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion> {
        match self.probe.ledger_answer() {
            Some(answer) => answer,
            None => self.inner.schema_ledger_version_for(kit_id),
        }
    }

    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        self.inner.table_exists(name)
    }

    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.migrate(schema)
    }

    fn rename_schema_kit(
        &self,
        old_kit_id: &str,
        new_kit_id: &str,
    ) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old_kit_id, new_kit_id)
    }

    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.probe.transactions.fetch_add(1, Ordering::SeqCst);
        self.inner.transaction(isolation, block)
    }
}

pub(super) fn with_probe(inner: &Arc<dyn Storage>) -> (Arc<dyn Storage>, Arc<RootProbe>) {
    let probe = Arc::new(RootProbe::default());
    let storage: Arc<dyn Storage> = Arc::new(ProbedStorage {
        inner: Arc::clone(inner),
        probe: Arc::clone(&probe),
    });
    (storage, probe)
}
