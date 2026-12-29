//! Shared test fixtures for the unit-group, integration-group and validation-group programs.
//!
//! `tests/` has no support crate. Each program declares `common`, and a test file
//! that needs a temp path uses `use crate::common;` and [`TempPath`]. The guard is
//! the same file the library unit tests compile, pulled in by `#[path]`, so there
//! is one implementation.

// Each program compiles this module once. Its test files share it and use only
// some items, and the library's unit tests compile the same source too, so dead code is allowed.
#[allow(dead_code)]
#[path = "../../src/test_support.rs"]
mod test_support;

pub(crate) use test_support::TempPath;

use std::collections::HashMap;
use vault_kit::{Block, NoteIR};

// ---------------------------------------------------------------------------
// Helper: build a minimal single-note corpus with the given stable_source_key.
// ---------------------------------------------------------------------------

// Only the containment tests of the unit and integration programs call it; the
// validation program compiles this module too, so dead code is allowed.
#[allow(dead_code)]
pub fn corpus_with_key(key: &str) -> Vec<NoteIR> {
    vec![NoteIR::new(
        key,
        vec![Block::markdown("test body")],
        HashMap::new(),
        vec![],
        vec![],
        "",
        None,
        None,
    )]
}

#[allow(dead_code)]
pub(crate) mod fault_storage {
    use std::{collections::BTreeMap, sync::{atomic::{AtomicBool, AtomicUsize, Ordering}, Arc}};

    use persistence_kit::{error::{StorageError, StorageResult}, inmemory::InMemoryStorage, EstateConfiguration, IsolationLevel, OrderClause, RowHandle, RowStore, SchemaDeclaration, SchemaKitRenameOutcome, Storage, StorageObserver, StoragePredicate, StorageRow, StorageTransaction, TypedValue};
    use uuid::Uuid;

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum FaultPoint<'a> {
        Insert(&'a str),
        FullSkipCorruptScan(&'a str),
        QueryIn(&'a str, &'a str),
        Never,
    }

    pub(crate) struct Fault {
        point: FaultPoint<'static>,
        error: StorageError,
        armed: AtomicBool,
        hits: AtomicUsize,
    }

    impl Fault {
        pub(crate) fn set_armed(&self, armed: bool) { self.armed.store(armed, Ordering::SeqCst); }
        pub(crate) fn hits(&self) -> usize { self.hits.load(Ordering::SeqCst) }
        fn trip(&self, reached: FaultPoint<'_>) -> StorageResult<()> {
            if self.point == reached && self.armed.swap(false, Ordering::SeqCst) {
                self.hits.fetch_add(1, Ordering::SeqCst);
                return Err(self.error.clone());
            }
            Ok(())
        }
    }

    pub(crate) fn fault_storage(point: FaultPoint<'static>, error: StorageError) -> (Arc<Fault>, Arc<dyn Storage>) {
        let fault = Arc::new(Fault { point, error, armed: AtomicBool::new(false), hits: AtomicUsize::new(0) });
        let inner = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
        (Arc::clone(&fault), Arc::new(FaultStorage { inner, fault }))
    }

    struct FaultStorage { inner: Arc<dyn Storage>, fault: Arc<Fault> }
    struct FaultRows { inner: Arc<dyn RowStore>, fault: Arc<Fault> }

    impl Storage for FaultStorage {
        fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
        fn row_store(&self) -> Arc<dyn RowStore> { Arc::new(FaultRows { inner: self.inner.row_store(), fault: Arc::clone(&self.fault) }) }
        fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> { self.inner.blob_store() }
        fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> { self.inner.audit_log() }
        fn observer(&self) -> Arc<dyn StorageObserver> { self.inner.observer() }
        fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
        fn close(&self) -> StorageResult<()> { self.inner.close() }
        fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
        fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> { self.inner.current_schema_version_for(kit_id) }
        fn has_no_tables(&self) -> StorageResult<bool> { self.inner.has_no_tables() }
        fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> { self.inner.rename_schema_kit(old, new) }
        fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
        fn capture_inventory_snapshot(&self, limits: persistence_kit::inventory_snapshot::InventorySnapshotLimits) -> persistence_kit::inventory_snapshot::InventorySnapshotResult<persistence_kit::inventory_snapshot::InventorySnapshot> { self.inner.capture_inventory_snapshot(limits) }
        fn dataset_store(&self) -> StorageResult<Arc<dyn persistence_kit::dataset_store::DatasetStore>> { self.inner.dataset_store() }
        fn merge_shard(&self, shard_path: &str, copy_sql: &[String]) -> StorageResult<()> { self.inner.merge_shard(shard_path, copy_sql) }
        fn encryption_pending(&self) -> bool { self.inner.encryption_pending() }
        fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<persistence_kit::SchemaLedgerVersion> { self.inner.schema_ledger_version_for(kit_id) }
        fn table_exists(&self, name: &str) -> StorageResult<bool> { self.inner.table_exists(name) }
        fn audit_table_exists(&self) -> StorageResult<bool> { self.inner.audit_table_exists() }
        fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing(schema) }
        fn schema_ladder_base(&self) -> Option<persistence_kit::SchemaLadderBase<'_>> { self.inner.schema_ladder_base() }
        fn database_has_user_tables(&self) -> StorageResult<bool> { self.inner.database_has_user_tables() }
        fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing_for_upgrade(schema) }
        fn with_bulk_writes(&self, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> { self.inner.with_bulk_writes(block) }
        fn with_bulk_writes_options(&self, options: persistence_kit::BulkWriteOptions, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> { self.inner.with_bulk_writes_options(options, block) }
        fn with_indices_dropped(&self, names: &[&str], block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> { self.inner.with_indices_dropped(names, block) }
        fn with_deferred_checkpoints(&self, wal_pages: i64, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> { self.inner.with_deferred_checkpoints(wal_pages, block) }
        fn checkpoint_wal(&self, mode: persistence_kit::WalCheckpointMode) -> StorageResult<persistence_kit::WalCheckpointResult> { self.inner.checkpoint_wal(mode) }
        fn estimated_reclaimable_bytes(&self) -> Result<i64, persistence_kit::maintenance::MaintenanceError> { self.inner.estimated_reclaimable_bytes() }
        fn perform_maintenance(&self, progress: Option<&(dyn Fn(persistence_kit::maintenance::MaintenanceProgress) + Send + Sync)>, should_cancel: Option<&(dyn Fn() -> bool + Send + Sync)>) -> Result<persistence_kit::maintenance::MaintenanceReport, persistence_kit::maintenance::MaintenanceError> { self.inner.perform_maintenance(progress, should_cancel) }
        fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> { self.inner.transaction(isolation, block) }
    }

    impl RowStore for FaultRows {
        fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
            self.fault.trip(FaultPoint::Insert(table))?;
            self.inner.insert(table, values)
        }
        fn upsert(&self, table: &str, values: BTreeMap<String, TypedValue>, conflicts: &[String]) -> StorageResult<RowHandle> { self.inner.upsert(table, values, conflicts) }
        fn update(&self, table: &str, values: BTreeMap<String, TypedValue>, predicate: &StoragePredicate) -> StorageResult<usize> { self.inner.update(table, values, predicate) }
        fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> { self.inner.delete(table, predicate) }
        fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> { self.inner.count(table, predicate) }
        fn query(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> {
            if let Some(StoragePredicate::In(column, _)) = predicate {
                self.fault.trip(FaultPoint::QueryIn(table, &column.name))?;
            }
            self.inner.query(table, predicate, order, limit, offset)
        }
        fn query_skip_corrupt(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> {
            if predicate.is_none() && limit.is_none() {
                self.fault.trip(FaultPoint::FullSkipCorruptScan(table))?;
            }
            self.inner.query_skip_corrupt(table, predicate, order, limit, offset)
        }
    }
}
