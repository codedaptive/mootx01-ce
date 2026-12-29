//! The shared probe for the import transaction tests: a timing storage and the
//! multi-part import it watches.
//!
//! The estate runs on SQLite, whose single connection serializes every writer:
//! the encode drain, the import tail's lexicon builds and the next import part
//! all wait for the open transaction. `import_policy::BULK_WINDOW` therefore
//! bounds how many rows one `capture_batch` transaction carries. The storage
//! below times every transaction from its begin to its commit or rollback and
//! counts the drawer rows each one carries. [`import_two_parts_over_the_window`]
//! runs the import through it, asserts every part lands whole, and returns the
//! [`Holds`] it measured.
//!
//! Two programs compile this file by `#[path]`: the integration program's
//! `import_row_bound` checks the most rows one transaction carried, and the
//! validation program's `import_hold_bound` checks the longest time one stayed open.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::error::StorageResult;
use persistence_kit::{BackendConfiguration, EstateConfiguration, IsolationLevel, OrderClause, RowHandle,
    RowStore, SchemaDeclaration, SchemaKitRenameOutcome, Storage, StorageObserver, StoragePredicate,
    StorageRow, StorageTransaction, TypedValue};
use uuid::Uuid;
use vault_kit::import_policy::BULK_WINDOW;
use vault_kit::json_import_bridge::JsonImportBridge;

use crate::common;
use common::TempPath;

const NOW: i64 = 1_790_000_100_000;

/// Begin-to-end timing and drawer-row count of every outermost `transaction`
/// block on the shared connection. Blocks nest (a `transaction` opened inside
/// `capture_batch`'s block is a savepoint), so only the outermost one starts
/// and stops the clock.
#[derive(Default)]
pub(crate) struct Holds {
    depth: Mutex<usize>, started: Mutex<Option<Instant>>, pub(crate) longest: Mutex<Duration>, blocks: Mutex<usize>,
    rows: Mutex<usize>, pub(crate) most_rows: Mutex<usize>,
}
impl Holds {
    fn begin(&self) {
        let mut depth = self.depth.lock().unwrap();
        if *depth == 0 { *self.started.lock().unwrap() = Some(Instant::now()); *self.blocks.lock().unwrap() += 1; *self.rows.lock().unwrap() = 0; }
        *depth += 1;
    }
    fn drawer_row(&self) { if *self.depth.lock().unwrap() > 0 { *self.rows.lock().unwrap() += 1; } }
    fn end(&self) {
        let mut depth = self.depth.lock().unwrap();
        if *depth == 0 { return; }
        *depth -= 1;
        if *depth == 0 {
            if let Some(start) = self.started.lock().unwrap().take() {
                let mut longest = self.longest.lock().unwrap();
                *longest = (*longest).max(start.elapsed());
            }
            let mut most = self.most_rows.lock().unwrap();
            *most = (*most).max(std::mem::take(&mut *self.rows.lock().unwrap()));
        }
    }
}

struct TimedStorage { inner: Arc<dyn Storage>, holds: Arc<Holds> }
impl Storage for TimedStorage {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> { Arc::new(TimedRows { base: self.inner.row_store(), holds: self.holds.clone() }) }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> { self.inner.current_schema_version_for(kit_id) }
    fn rename_schema_kit(&self, old_kit_id: &str, new_kit_id: &str) -> StorageResult<SchemaKitRenameOutcome> { self.inner.rename_schema_kit(old_kit_id, new_kit_id) }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn capture_inventory_snapshot(&self, limits: persistence_kit::inventory_snapshot::InventorySnapshotLimits) -> persistence_kit::inventory_snapshot::InventorySnapshotResult<persistence_kit::inventory_snapshot::InventorySnapshot> { self.inner.capture_inventory_snapshot(limits) }
    fn dataset_store(&self) -> StorageResult<Arc<dyn persistence_kit::dataset_store::DatasetStore>> { self.inner.dataset_store() }
    fn merge_shard(&self, shard_path: &str, copy_sql: &[String]) -> StorageResult<()> { self.inner.merge_shard(shard_path, copy_sql) }
    fn encryption_pending(&self) -> bool { self.inner.encryption_pending() }
    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<persistence_kit::SchemaLedgerVersion> { self.inner.schema_ledger_version_for(kit_id) }
    fn table_exists(&self, name: &str) -> StorageResult<bool> { self.inner.table_exists(name) }
    fn audit_table_exists(&self) -> StorageResult<bool> { self.inner.audit_table_exists() }
    fn has_no_tables(&self) -> StorageResult<bool> { self.inner.has_no_tables() }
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
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        self.holds.begin();
        let holds = self.holds.clone();
        let result = self.inner.transaction(isolation, &mut |txn| block(&TimedTxn { inner: txn, holds: holds.clone() }));
        self.holds.end();
        result
    }
}

/// A transaction handle whose row store counts the drawer rows written in it.
struct TimedTxn<'a> { inner: &'a dyn StorageTransaction, holds: Arc<Holds> }
impl StorageTransaction for TimedTxn<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> { Arc::new(TimedRows { base: self.inner.row_store(), holds: self.holds.clone() }) }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> { self.inner.audit_log() }
}

struct TimedRows { base: Arc<dyn RowStore>, holds: Arc<Holds> }
impl RowStore for TimedRows {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        if table == "drawers" { self.holds.drawer_row(); }
        self.base.insert(table, values)
    }
    fn upsert(&self, table: &str, values: BTreeMap<String, TypedValue>, conflicts: &[String]) -> StorageResult<RowHandle> { self.base.upsert(table, values, conflicts) }
    fn update(&self, table: &str, values: BTreeMap<String, TypedValue>, predicate: &StoragePredicate) -> StorageResult<usize> { self.base.update(table, values, predicate) }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> { self.base.delete(table, predicate) }
    fn insert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { self.base.insert_sync(table, values) }
    fn upsert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>, conflicts: &[String]) -> StorageResult<RowHandle> { self.base.upsert_sync(table, values, conflicts) }
    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> { self.base.delete_sync(table, predicate) }
    fn query(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> { self.base.query(table, predicate, order, limit, offset) }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> { self.base.count(table, predicate) }
    fn query_projected(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> { self.base.query_projected(table, columns, predicate, order, limit, offset) }
    fn query_skip_corrupt(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> { self.base.query_skip_corrupt(table, predicate, order, limit, offset) }
    fn query_projected_skip_corrupt(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> { self.base.query_projected_skip_corrupt(table, columns, predicate, order, limit, offset) }
    fn query_as_of(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>, as_of: Option<substrate_types::AsOfCoordinate>) -> StorageResult<Vec<StorageRow>> { self.base.query_as_of(table, predicate, order, limit, offset, as_of) }
    fn query_projected_as_of(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>, as_of: Option<substrate_types::AsOfCoordinate>) -> StorageResult<Vec<StorageRow>> { self.base.query_projected_as_of(table, columns, predicate, order, limit, offset, as_of) }
    fn query_skip_corrupt_as_of(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>, as_of: Option<substrate_types::AsOfCoordinate>) -> StorageResult<(Vec<StorageRow>, usize)> { self.base.query_skip_corrupt_as_of(table, predicate, order, limit, offset, as_of) }
}

/// One seed file: `wings` wings of `per_wing` records each, ids unique to `part`.
/// The returned guard removes the file when it drops.
fn write_part(part: usize, wings: usize, per_wing: usize) -> TempPath {
    let records: Vec<String> = (0..wings).flat_map(|wing| (0..per_wing).map(move |record| format!(
        "{{\"id\":\"p{part}-w{wing}-r{record}\",\"content\":\"part {part} wing {wing} note {record} about the harbour ferry timetable\",\
         \"event_time\":\"2026-01-01T00:00:00Z\",\"room\":\"notes\",\"wing\":\"person-{wing}\"}}"))).collect();
    let json = format!("{{\"format_version\":1,\"name\":\"part-{part}\",\"records\":[{}]}}", records.join(","));
    let path = TempPath::file("import-hold-bound", "json");
    std::fs::write(path.path(), json).unwrap();
    path
}

/// Imports two parts of BULK_WINDOW + 1 = 2,001 records each (23 wings x 87) into an estate
/// on a real SQLite file through the timing storage, asserts every row lands, and returns
/// what the storage measured.
// A part one row over the window is the smallest part that must be split into two
// transactions. The part size is tied to import_policy::BULK_WINDOW (pub), so it stays the
// smallest that proves the split if the window changes.
pub(crate) fn import_two_parts_over_the_window() -> Arc<Holds> {
    let sqlite = TempPath::file("import-hold-bound", "sqlite");
    let inner: Arc<dyn Storage> = Arc::new(persistence_kit::SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: sqlite.path().display().to_string(), busy_timeout_secs: 5.0 })).unwrap());
    let holds = Arc::new(Holds::default());
    let storage: Arc<dyn Storage> = Arc::new(TimedStorage { inner, holds: holds.clone() });
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_dyn_storage(storage, NOW, None).unwrap());
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(store, OwnerCredentials::new("import-hold-bound"), 0, 100).unwrap();
    let coordinator = Arc::new(Mutex::new(coordinator));

    let (parts, wings, per_wing) = (2, 23, 87);
    assert_eq!(wings * per_wing, BULK_WINDOW + 1, "a part is one row over the window");
    let mut written = 0u64;
    for part in 0..parts {
        let seed = write_part(part, wings, per_wing);
        let report = JsonImportBridge::new(Arc::clone(&coordinator))
            .import_seed(seed.path(), &handle, None, NOW, None, genius_locus_kit::EncodeSpeed::Foreground)
            .expect("each part lands whole");
        assert_eq!(report.drawers_written, wings * per_wing);
        written += report.drawers_written as u64;
    }
    assert_eq!(written as usize, parts * wings * per_wing);
    assert_eq!(coordinator.lock().unwrap().all_drawers(&handle).unwrap().len(), parts * wings * per_wing, "every row is stored");
    holds
}
