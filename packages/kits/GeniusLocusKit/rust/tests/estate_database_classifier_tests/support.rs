//! Shared setup for the database classifier suites: the SQLite-configured
//! InMemory storage, a SQLite storage opener, the Storage-refusal assertion
//! and a foreign SQLite file.

use std::path::Path;
use std::sync::Arc;

use genius_locus_kit::estate_format::EstateFormatError;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{BackendConfiguration, EstateConfiguration, SchemaLedgerVersion, SqliteStorage, Storage};
use uuid::Uuid;

pub(super) const NOW: i64 = 1_700_000_000;
pub(super) const DB: &str = "estate.sqlite";

/// An InMemory storage that reports a SQLite configuration: what `classify`
/// sees of a SQLite storage, with no file behind it. Shared with
/// provision_creation_only_tests.
pub(crate) struct SqliteConfiguredMemoryStorage {
    pub(crate) inner: Arc<InMemoryStorage>,
    pub(crate) configuration: EstateConfiguration,
}

impl Storage for SqliteConfiguredMemoryStorage {
    fn configuration(&self) -> &EstateConfiguration { &self.configuration }
    fn row_store(&self) -> Arc<dyn persistence_kit::row_store::RowStore> { self.inner.row_store() }
    fn blob_store(&self) -> Arc<dyn persistence_kit::blob_store::BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn persistence_kit::audit_log::AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn persistence_kit::observer::StorageObserver> { self.inner.observer() }
    fn capture_inventory_snapshot(
        &self,
        limits: persistence_kit::inventory_snapshot::InventorySnapshotLimits,
    ) -> persistence_kit::inventory_snapshot::InventorySnapshotResult<persistence_kit::inventory_snapshot::InventorySnapshot> {
        self.inner.capture_inventory_snapshot(limits)
    }
    fn dataset_store(&self) -> persistence_kit::error::StorageResult<Arc<dyn persistence_kit::dataset_store::DatasetStore>> {
        self.inner.dataset_store()
    }
    fn merge_shard(&self, shard_path: &str, copy_sql: &[String]) -> persistence_kit::error::StorageResult<()> {
        self.inner.merge_shard(shard_path, copy_sql)
    }
    fn encryption_pending(&self) -> bool { self.inner.encryption_pending() }
    fn open(&self, schema: &persistence_kit::schema::SchemaDeclaration) -> persistence_kit::error::StorageResult<()> {
        self.inner.open(schema)
    }
    fn close(&self) -> persistence_kit::error::StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> persistence_kit::error::StorageResult<i32> { self.inner.current_schema_version() }
    fn current_schema_version_for(&self, kit_id: &str) -> persistence_kit::error::StorageResult<i32> {
        self.inner.current_schema_version_for(kit_id)
    }
    fn schema_ledger_version_for(&self, kit_id: &str) -> persistence_kit::error::StorageResult<SchemaLedgerVersion> {
        self.inner.schema_ledger_version_for(kit_id)
    }
    fn table_exists(&self, name: &str) -> persistence_kit::error::StorageResult<bool> { self.inner.table_exists(name) }
    fn has_no_tables(&self) -> persistence_kit::error::StorageResult<bool> { self.inner.has_no_tables() }
    fn open_existing(&self, schema: &persistence_kit::schema::SchemaDeclaration) -> persistence_kit::error::StorageResult<()> {
        self.inner.open_existing(schema)
    }
    fn rename_schema_kit(&self, old: &str, new: &str) -> persistence_kit::error::StorageResult<persistence_kit::storage::SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old, new)
    }
    fn migrate(&self, schema: &persistence_kit::schema::SchemaDeclaration) -> persistence_kit::error::StorageResult<()> {
        self.inner.migrate(schema)
    }
    fn transaction(
        &self,
        isolation: persistence_kit::storage::IsolationLevel,
        block: &mut dyn FnMut(&dyn persistence_kit::storage::StorageTransaction) -> persistence_kit::error::StorageResult<()>,
    ) -> persistence_kit::error::StorageResult<()> {
        self.inner.transaction(isolation, block)
    }
    fn with_bulk_writes(&self, block: &mut dyn FnMut() -> persistence_kit::error::StorageResult<()>) -> persistence_kit::error::StorageResult<()> {
        self.inner.with_bulk_writes(block)
    }
    fn with_deferred_checkpoints(&self, wal_pages: i64, block: &mut dyn FnMut() -> persistence_kit::error::StorageResult<()>) -> persistence_kit::error::StorageResult<()> {
        self.inner.with_deferred_checkpoints(wal_pages, block)
    }
    fn estimated_reclaimable_bytes(&self) -> Result<i64, persistence_kit::maintenance::MaintenanceError> {
        self.inner.estimated_reclaimable_bytes()
    }
    fn perform_maintenance(
        &self,
        progress: Option<&(dyn Fn(persistence_kit::maintenance::MaintenanceProgress) + Send + Sync)>,
        should_cancel: Option<&(dyn Fn() -> bool + Send + Sync)>,
    ) -> Result<persistence_kit::maintenance::MaintenanceReport, persistence_kit::maintenance::MaintenanceError> {
        self.inner.perform_maintenance(progress, should_cancel)
    }
}

pub(super) fn sqlite_storage(path: &Path) -> SqliteStorage {
    SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.display().to_string(), busy_timeout_secs: 5.0 },
    ))
    .expect("open SQLite storage")
}

pub(super) fn assert_storage_refusal(outcome: Result<Option<genius_locus_kit::NewEstateDatabase>, EstateFormatError>, needle: &str) {
    match outcome {
        Err(EstateFormatError::Storage(reason)) => {
            assert!(reason.contains(needle), "the refusal names the cause ({needle}), got {reason}")
        }
        other => panic!("expected a Storage refusal naming {needle}, got {other:?}"),
    }
}

/// A database file holding one non-LocusKit table: bytes that are SQLite but
/// not an estate (no PersistenceKit ledger).
pub(super) fn foreign_sqlite_file(path: &Path) {
    let connection = persistence_kit::encryption::sqlite_open_v2(
        path,
        rusqlite::OpenFlags::SQLITE_OPEN_READ_WRITE | rusqlite::OpenFlags::SQLITE_OPEN_CREATE,
    )
    .expect("SQLite initialisation refused")
    .expect("open a foreign SQLite file");
    connection
        .execute_batch("CREATE TABLE notes (body TEXT); INSERT INTO notes VALUES ('x');")
        .expect("write it");
}
