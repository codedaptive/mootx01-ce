// A single recording storage and its transactional row/blob/audit views.
// Past 150 lines: the Storage and transactional store traits are forwarded together.
use std::collections::{BTreeMap, HashSet};
use std::sync::{Arc, Mutex};
use persistence_kit::{AuditEvent, AuditLog, BlobKey, BlobStore, BulkWriteOptions, EstateConfiguration,
    IsolationLevel, OrderClause, RowHandle, RowKey, RowStore, SchemaDeclaration, SchemaKitRenameOutcome,
    SchemaLedgerVersion, Storage, StorageObserver, StoragePredicate, StorageResult, StorageRow,
    StorageTransaction, TypedValue, WalCheckpointMode, WalCheckpointResult};
use substrate_types::hlc::HLC;

#[derive(Debug, Clone)]
pub(super) struct WriteRecord {
    pub surface: &'static str,
    pub op: &'static str,
    pub table: String,
    pub values: BTreeMap<String, TypedValue>,
    pub predicate: Option<StoragePredicate>,
    pub detail: String,
}

type Log = Arc<Mutex<Vec<WriteRecord>>>;

fn record(log: &Log, surface: &'static str, op: &'static str, table: &str,
          values: BTreeMap<String, TypedValue>, predicate: Option<StoragePredicate>, detail: String) {
    log.lock().unwrap().push(WriteRecord { surface, op, table: table.into(), values, predicate, detail });
}

pub(super) struct RowRecordingStorage {
    base: Arc<dyn Storage>,
    pub writes: Log,
}
impl RowRecordingStorage {
    pub fn new(base: Arc<dyn Storage>) -> Self { Self { base, writes: Arc::new(Mutex::new(Vec::new())) } }
}

struct Rows { base: Arc<dyn RowStore>, log: Log, surface: &'static str }
impl RowStore for Rows {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        record(&self.log, self.surface, "insert", table, values.clone(), None, String::new());
        self.base.insert(table, values)
    }
    fn upsert(&self, table: &str, values: BTreeMap<String, TypedValue>, columns: &[String]) -> StorageResult<RowHandle> {
        record(&self.log, self.surface, "upsert", table, values.clone(), None, format!("{columns:?}"));
        self.base.upsert(table, values, columns)
    }
    fn update(&self, table: &str, values: BTreeMap<String, TypedValue>, predicate: &StoragePredicate) -> StorageResult<usize> {
        record(&self.log, self.surface, "update", table, values.clone(), Some(predicate.clone()), String::new());
        self.base.update(table, values, predicate)
    }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        record(&self.log, self.surface, "delete", table, BTreeMap::new(), Some(predicate.clone()), String::new());
        self.base.delete(table, predicate)
    }
    fn insert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        record(&self.log, self.surface, "insert_sync", table, values.clone(), None, String::new());
        self.base.insert_sync(table, values)
    }
    fn upsert_sync(&self, table: &str, values: BTreeMap<String, TypedValue>, columns: &[String]) -> StorageResult<RowHandle> {
        record(&self.log, self.surface, "upsert_sync", table, values.clone(), None, format!("{columns:?}"));
        self.base.upsert_sync(table, values, columns)
    }
    fn delete_sync(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        record(&self.log, self.surface, "delete_sync", table, BTreeMap::new(), Some(predicate.clone()), String::new());
        self.base.delete_sync(table, predicate)
    }
    fn query(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        self.base.query(table, predicate, order, limit, offset)
    }
    fn query_projected(&self, table: &str, columns: &[&str], predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        self.base.query_projected(table, columns, predicate, order, limit, offset)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> { self.base.count(table, predicate) }
    fn count_grouped(&self, table: &str, group: &persistence_kit::GroupKey, predicate: Option<&StoragePredicate>) -> StorageResult<Vec<persistence_kit::RowGroupCount>> {
        self.base.count_grouped(table, group, predicate)
    }
}

struct Blobs { base: Arc<dyn BlobStore>, log: Log, surface: &'static str }
impl BlobStore for Blobs {
    fn put(&self, key: &str, bytes: &[u8]) -> StorageResult<()> {
        record(&self.log, self.surface, "put", "", BTreeMap::new(), None, key.into());
        self.base.put(key, bytes)
    }
    fn delete(&self, key: &str) -> StorageResult<()> {
        record(&self.log, self.surface, "delete", "", BTreeMap::new(), None, key.into());
        self.base.delete(key)
    }
    fn get(&self, key: &str) -> StorageResult<Option<Vec<u8>>> { self.base.get(key) }
    fn exists(&self, key: &str) -> StorageResult<bool> { self.base.exists(key) }
    fn size(&self, key: &str) -> StorageResult<Option<usize>> { self.base.size(key) }
    fn list_keys(&self) -> StorageResult<Vec<BlobKey>> { self.base.list_keys() }
}

struct Audit { base: Arc<dyn AuditLog>, log: Log, surface: &'static str }
impl AuditLog for Audit {
    fn append(&self, event: AuditEvent) -> StorageResult<()> {
        record(&self.log, self.surface, "append", "_storagekit_audit", BTreeMap::new(), None, format!("{event:?}"));
        self.base.append(event)
    }
    fn append_batch(&self, events: Vec<AuditEvent>) -> StorageResult<()> {
        record(&self.log, self.surface, "append_batch", "_storagekit_audit", BTreeMap::new(), None, format!("{events:?}"));
        self.base.append_batch(events)
    }
    fn iterate(&self, after: Option<HLC>, row_id: Option<RowKey>, limit: usize) -> StorageResult<Vec<AuditEvent>> { self.base.iterate(after, row_id, limit) }
    fn events_for_row(&self, row_id: RowKey) -> StorageResult<Vec<AuditEvent>> { self.base.events_for_row(row_id) }
    fn row_ids_with_audit_verbs(&self, ids: &[RowKey], verbs: &[&str]) -> StorageResult<HashSet<RowKey>> { self.base.row_ids_with_audit_verbs(ids, verbs) }
    fn count(&self) -> StorageResult<usize> { self.base.count() }
}

struct Transaction<'a> { base: &'a dyn StorageTransaction, log: Log }
impl StorageTransaction for Transaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> { Arc::new(Rows { base: self.base.row_store(), log: self.log.clone(), surface: "transaction.row_store" }) }
    fn blob_store(&self) -> Arc<dyn BlobStore> { Arc::new(Blobs { base: self.base.blob_store(), log: self.log.clone(), surface: "transaction.blob_store" }) }
    fn audit_log(&self) -> Arc<dyn AuditLog> { Arc::new(Audit { base: self.base.audit_log(), log: self.log.clone(), surface: "transaction.audit_log" }) }
}

impl Storage for RowRecordingStorage {
    fn configuration(&self) -> &EstateConfiguration { self.base.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> { Arc::new(Rows { base: self.base.row_store(), log: self.writes.clone(), surface: "row_store" }) }
    fn blob_store(&self) -> Arc<dyn BlobStore> { Arc::new(Blobs { base: self.base.blob_store(), log: self.writes.clone(), surface: "blob_store" }) }
    fn audit_log(&self) -> Arc<dyn AuditLog> { Arc::new(Audit { base: self.base.audit_log(), log: self.writes.clone(), surface: "audit_log" }) }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.base.observer() }
    fn capture_inventory_snapshot(&self, limits: persistence_kit::InventorySnapshotLimits) -> persistence_kit::InventorySnapshotResult<persistence_kit::InventorySnapshot> { self.base.capture_inventory_snapshot(limits) }
    fn dataset_store(&self) -> StorageResult<Arc<dyn persistence_kit::dataset_store::DatasetStore>> { self.base.dataset_store() }
    fn merge_shard(&self, path: &str, sql: &[String]) -> StorageResult<()> {
        record(&self.writes, "storage", "merge_shard", "", BTreeMap::new(), None, format!("{path:?} {sql:?}"));
        self.base.merge_shard(path, sql)
    }
    fn encryption_pending(&self) -> bool { self.base.encryption_pending() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.base.open(schema) }
    fn close(&self) -> StorageResult<()> { self.base.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.base.current_schema_version() }
    fn current_schema_version_for(&self, kit: &str) -> StorageResult<i32> { self.base.current_schema_version_for(kit) }
    fn schema_ledger_version_for(&self, kit: &str) -> StorageResult<SchemaLedgerVersion> { self.base.schema_ledger_version_for(kit) }
    fn table_exists(&self, name: &str) -> StorageResult<bool> { self.base.table_exists(name) }
    fn audit_table_exists(&self) -> StorageResult<bool> { self.base.audit_table_exists() }
    fn has_no_tables(&self) -> StorageResult<bool> { self.base.has_no_tables() }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.base.open_existing(schema) }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> { self.base.rename_schema_kit(old, new) }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.base.migrate(schema) }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        self.base.transaction(isolation, &mut |tx| block(&Transaction { base: tx, log: self.writes.clone() }))
    }
    fn with_bulk_writes(&self, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        record(&self.writes, "storage", "with_bulk_writes", "", BTreeMap::new(), None, String::new());
        self.base.with_bulk_writes(block)
    }
    fn with_bulk_writes_options(&self, options: BulkWriteOptions, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> {
        record(&self.writes, "storage", "with_bulk_writes_options", "", BTreeMap::new(), None, String::new());
        self.base.with_bulk_writes_options(options, block)
    }
    fn with_indices_dropped(&self, names: &[&str], block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> { self.base.with_indices_dropped(names, block) }
    fn with_deferred_checkpoints(&self, pages: i64, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> { self.base.with_deferred_checkpoints(pages, block) }
    fn checkpoint_wal(&self, mode: WalCheckpointMode) -> StorageResult<WalCheckpointResult> { self.base.checkpoint_wal(mode) }
    fn estimated_reclaimable_bytes(&self) -> Result<i64, persistence_kit::maintenance::MaintenanceError> { self.base.estimated_reclaimable_bytes() }
    fn perform_maintenance(&self, progress: Option<&(dyn Fn(persistence_kit::maintenance::MaintenanceProgress) + Send + Sync)>, cancel: Option<&(dyn Fn() -> bool + Send + Sync)>) -> Result<persistence_kit::maintenance::MaintenanceReport, persistence_kit::maintenance::MaintenanceError> { self.base.perform_maintenance(progress, cancel) }
}

