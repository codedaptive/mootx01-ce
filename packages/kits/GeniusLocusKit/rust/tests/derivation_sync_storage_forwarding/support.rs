// Shared setup for derivation_sync_storage_forwarding: the test schema, the
// recorded answers, the recording base `Recording`, and the builders that
// wrap it in a `DerivationSyncStorage`.

use std::sync::{Arc, Mutex};

use genius_locus_kit::derivation_sync_storage::DerivationSyncStorage;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::maintenance::{MaintenanceError, MaintenanceProgress, MaintenanceReport};
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use persistence_kit::*;
use uuid::Uuid;

pub(super) const COPY_ITEMS: &str = "INSERT OR REPLACE INTO items (id, val) SELECT id, val FROM shard.items ORDER BY id";

/// The value the recording base answers `estimated_reclaimable_bytes` with.
/// Any non-zero value works; 0 is the trait default, so it cannot discriminate.
pub(super) const RECORDED_RECLAIMABLE_BYTES: i64 = 4242;
pub(super) const RECORDED_CHECKPOINT: WalCheckpointResult = WalCheckpointResult { busy: true, log: 7, checkpointed: 3 };

pub(super) fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new("derivation-sync-storage-forwarding", 1, vec![TableDeclaration::new(
        "items",
        vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("val")],
        vec!["id".to_string()],
    )])
}

/// A base that records calls to the defaulted methods under test. It delegates
/// to `inner` except for controlled checkpoint, maintenance and encryption-pending answers
/// and an optional injected no-tables outcome, so tests can distinguish
/// forwarding from defaults. `has_no_tables` returns the fixed `no_tables`
/// outcome when one is set, and otherwise `inner`'s own answer.
pub(super) struct Recording { inner: Arc<dyn Storage>, calls: Mutex<Vec<String>>, no_tables: Option<StorageResult<bool>> }

impl Recording {
    pub(super) fn calls(&self) -> Vec<String> { self.calls.lock().unwrap().clone() }
    fn note(&self, call: String) { self.calls.lock().unwrap().push(call); }
}

impl Storage for Recording {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> { self.inner.row_store() }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> { self.inner.rename_schema_kit(old, new) }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        self.inner.transaction(isolation, block)
    }
    fn merge_shard(&self, shard_path: &str, copy_sql: &[String]) -> StorageResult<()> {
        self.note(format!("merge_shard {shard_path} {}", copy_sql.len()));
        self.inner.merge_shard(shard_path, copy_sql)
    }
    fn with_bulk_writes(&self, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.note("with_bulk_writes".into());
        self.inner.with_bulk_writes(block)
    }
    fn with_bulk_writes_options(&self, options: BulkWriteOptions, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.note(format!("with_bulk_writes_options relaxes_durability={}", options.relaxes_durability));
        self.inner.with_bulk_writes_options(options, block)
    }
    fn with_indices_dropped(&self, names: &[&str], block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.note(format!("with_indices_dropped {}", names.join(",")));
        self.inner.with_indices_dropped(names, block)
    }
    fn with_deferred_checkpoints(&self, wal_pages: i64, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        self.note(format!("with_deferred_checkpoints {wal_pages}"));
        self.inner.with_deferred_checkpoints(wal_pages, block)
    }
    fn checkpoint_wal(&self, mode: WalCheckpointMode) -> StorageResult<WalCheckpointResult> {
        self.note(format!("checkpoint_wal {mode:?}"));
        Ok(RECORDED_CHECKPOINT)
    }
    fn estimated_reclaimable_bytes(&self) -> Result<i64, MaintenanceError> {
        self.note("estimated_reclaimable_bytes".into());
        Ok(RECORDED_RECLAIMABLE_BYTES)
    }
    fn perform_maintenance(
        &self,
        progress: Option<&(dyn Fn(MaintenanceProgress) + Send + Sync)>,
        should_cancel: Option<&(dyn Fn() -> bool + Send + Sync)>,
    ) -> Result<MaintenanceReport, MaintenanceError> {
        // Calls the caller's cancel probe once, so the test sees the probe
        // it passed is the one that arrived, not a dropped `None`.
        let cancel = should_cancel.map(|probe| probe());
        self.note(format!("perform_maintenance progress={} cancel={cancel:?}", progress.is_some()));
        Ok(MaintenanceReport::no_op("recording", "the base answered"))
    }
    /// True, the opposite of the trait default, so a test can tell the base's
    /// answer from the default's.
    fn encryption_pending(&self) -> bool {
        self.note("encryption_pending".into());
        true
    }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.note(format!("open_existing {}", schema.kit_id));
        self.inner.open_existing(schema)
    }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.note(format!("open_existing_for_upgrade {}", schema.kit_id));
        self.inner.open_existing_for_upgrade(schema)
    }
    fn database_has_user_tables(&self) -> StorageResult<bool> {
        self.note("database_has_user_tables".into());
        self.inner.database_has_user_tables()
    }
    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        self.note(format!("table_exists {name}"));
        self.inner.table_exists(name)
    }
    /// True, the opposite of the trait default's `FeatureGated`, so a test can
    /// tell the base's answer from the default's.
    fn audit_table_exists(&self) -> StorageResult<bool> {
        self.note("audit_table_exists".into());
        Ok(true)
    }
    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion> {
        self.note(format!("schema_ledger_version_for {kit_id}"));
        self.inner.schema_ledger_version_for(kit_id)
    }
    fn has_no_tables(&self) -> StorageResult<bool> {
        self.note("has_no_tables".into());
        match &self.no_tables {
            Some(outcome) => outcome.clone(),
            None => self.inner.has_no_tables(),
        }
    }
}

pub(super) fn recording() -> (Arc<Recording>, DerivationSyncStorage) {
    let (base, wrapper) = unopened_recording();
    base.inner.open(&schema()).unwrap();
    (base, wrapper)
}

/// A recording base over an in-memory storage never opened, so its schema
/// ledger is absent (PersistenceKit: the ledger exists once an open or migrate
/// has passed validation).
pub(super) fn unopened_recording() -> (Arc<Recording>, DerivationSyncStorage) {
    unopened_recording_answering(None)
}

/// A never-opened base with an optional injected `has_no_tables` outcome, so a
/// test controls the fact the wrapper carries; `None` delegates to the inner base.
pub(super) fn unopened_recording_answering(no_tables: Option<StorageResult<bool>>) -> (Arc<Recording>, DerivationSyncStorage) {
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::new(EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::InMemory)));
    let base = Arc::new(Recording { inner, calls: Mutex::new(Vec::new()), no_tables });
    let as_storage: Arc<dyn Storage> = base.clone();
    (base, DerivationSyncStorage::with_source_access(as_storage, Arc::new(|_, _| Ok(true))))
}
