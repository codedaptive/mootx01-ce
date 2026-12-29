//! Faulting-audit storage and live estate fixtures. The full Storage forwarding
//! and its transaction and audit seams keep this fixture over 150 lines.
use std::{collections::{BTreeMap, HashSet}, sync::{Arc, Mutex}};

use aria_mcp::estate_registry::EstateOpening;
use genius_locus_kit::estate_database_classifier::{classify, EstateDatabaseState};
use locus_kit::{drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore};
use persistence_kit::{
    audit_log::{AuditEvent, AuditLog}, blob_store::BlobStore,
    error::{StorageError, StorageResult}, inmemory::InMemoryStorage,
    observer::StorageObserver, row_store::RowStore, schema::SchemaDeclaration,
    storage::{EstateConfiguration, IsolationLevel, SchemaKitRenameOutcome, Storage, StorageTransaction},
    types::RowKey,
};
use substrate_types::hlc::HLC;

use aria_mcp::estate_registry::EstateRegistry;
use genius_locus_kit::audit::UnifiedAuditVerb;
use locus_kit::adjectives::AdjectiveSensitivity;
use persistence_kit::{Column, StoragePredicate, types::TypedValue};
use serde_json::json;
use uuid::Uuid;

use crate::first_party_call_support::{args, filed_memory};
use crate::test_support::SelectedV2Session;

struct RefusingAudit {
    inner: Arc<dyn AuditLog>,
    failed: Arc<Mutex<Option<Uuid>>>,
}

impl AuditLog for RefusingAudit {
    fn append(&self, event: AuditEvent) -> StorageResult<()> {
        if *self.failed.lock().unwrap() == Some(event.row_id)
            && event.verb == UnifiedAuditVerb::SensitivityReadUnderGrant.raw_value() {
            return Err(StorageError::BackendUnavailable { reason: "injected audit refusal".into() });
        }
        self.inner.append(event)
    }
    fn append_batch(&self, events: Vec<AuditEvent>) -> StorageResult<()> {
        if events.iter().any(|event| *self.failed.lock().unwrap() == Some(event.row_id)
            && event.verb == UnifiedAuditVerb::SensitivityReadUnderGrant.raw_value()) {
            return Err(StorageError::BackendUnavailable { reason: "injected audit refusal".into() });
        }
        self.inner.append_batch(events)
    }
    fn iterate(&self, after: Option<HLC>, row: Option<RowKey>, limit: usize) -> StorageResult<Vec<AuditEvent>> {
        self.inner.iterate(after, row, limit)
    }
    fn events_for_row(&self, row: RowKey) -> StorageResult<Vec<AuditEvent>> { self.inner.events_for_row(row) }
    fn row_ids_with_audit_verbs(&self, rows: &[RowKey], verbs: &[&str]) -> StorageResult<HashSet<RowKey>> {
        self.inner.row_ids_with_audit_verbs(rows, verbs)
    }
    fn count(&self) -> StorageResult<usize> { self.inner.count() }
}

struct RefusingTransaction<'a> {
    inner: &'a dyn StorageTransaction,
    failed: Arc<Mutex<Option<Uuid>>>,
}
impl StorageTransaction for RefusingTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> { self.inner.row_store() }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        Arc::new(RefusingAudit { inner: self.inner.audit_log(), failed: self.failed.clone() })
    }
}

struct RefusingStorage {
    inner: Arc<dyn Storage>,
    failed: Arc<Mutex<Option<Uuid>>>,
}
impl Storage for RefusingStorage {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn has_no_tables(&self) -> StorageResult<bool> { self.inner.has_no_tables() }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing(schema) }
    fn table_exists(&self, name: &str) -> StorageResult<bool> { self.inner.table_exists(name) }
    fn audit_table_exists(&self) -> StorageResult<bool> { self.inner.audit_table_exists() }
    fn schema_ledger_version_for(&self, kit: &str) -> StorageResult<persistence_kit::storage::SchemaLedgerVersion> { self.inner.schema_ledger_version_for(kit) }
    fn current_schema_version_for(&self, kit: &str) -> StorageResult<i32> { self.inner.current_schema_version_for(kit) }
    fn dataset_store(&self) -> StorageResult<Arc<dyn persistence_kit::dataset_store::DatasetStore>> { self.inner.dataset_store() }
    fn row_store(&self) -> Arc<dyn RowStore> { self.inner.row_store() }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        Arc::new(RefusingAudit { inner: self.inner.audit_log(), failed: self.failed.clone() })
    }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.inner.observer() }
    fn capture_inventory_snapshot(&self, limits: persistence_kit::inventory_snapshot::InventorySnapshotLimits) -> persistence_kit::inventory_snapshot::InventorySnapshotResult<persistence_kit::inventory_snapshot::InventorySnapshot> { self.inner.capture_inventory_snapshot(limits) }
    fn merge_shard(&self, path: &str, sql: &[String]) -> StorageResult<()> { self.inner.merge_shard(path, sql) }
    fn encryption_pending(&self) -> bool { self.inner.encryption_pending() }
    fn with_bulk_writes(&self, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> { self.inner.with_bulk_writes(block) }
    fn with_bulk_writes_options(&self, options: persistence_kit::bulk_write_options::BulkWriteOptions, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> { self.inner.with_bulk_writes_options(options, block) }
    fn with_indices_dropped(&self, names: &[&str], block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> { self.inner.with_indices_dropped(names, block) }
    fn with_deferred_checkpoints(&self, pages: i64, block: &mut dyn FnMut() -> StorageResult<()>) -> StorageResult<()> { self.inner.with_deferred_checkpoints(pages, block) }
    fn checkpoint_wal(&self, mode: persistence_kit::wal_checkpoint_mode::WalCheckpointMode) -> StorageResult<persistence_kit::wal_checkpoint_result::WalCheckpointResult> { self.inner.checkpoint_wal(mode) }
    fn estimated_reclaimable_bytes(&self) -> Result<i64, persistence_kit::maintenance::MaintenanceError> { self.inner.estimated_reclaimable_bytes() }
    fn perform_maintenance(&self, progress: Option<&(dyn Fn(persistence_kit::maintenance::MaintenanceProgress) + Send + Sync)>, cancel: Option<&(dyn Fn() -> bool + Send + Sync)>) -> Result<persistence_kit::maintenance::MaintenanceReport, persistence_kit::maintenance::MaintenanceError> { self.inner.perform_maintenance(progress, cancel) }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old, new)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        self.inner.transaction(isolation, &mut |txn| {
            block(&RefusingTransaction { inner: txn, failed: self.failed.clone() })
        })
    }
}

pub(super) fn fixture_session() -> (SelectedV2Session, Arc<dyn Storage>, Arc<Mutex<Option<Uuid>>>) {
    let failed = Arc::new(Mutex::new(None));
    let storage: Arc<dyn Storage> = Arc::new(RefusingStorage {
        inner: Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())), failed: failed.clone(),
    });
    let token = match classify(storage.as_ref()).unwrap() {
        EstateDatabaseState::New(token) => token,
        state => panic!("expected new storage: {state:?}"),
    };
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_dyn_storage(
        storage.clone(), 1_700_000_000_000, None).unwrap());
    let registry = EstateRegistry::new_inmemory_over_store(store, token, EstateOpening::TRANSIENT).unwrap();
    (SelectedV2Session::new(registry), storage, failed)
}

pub(super) fn arm_grant(session: &SelectedV2Session, storage: &dyn Storage, failed: &Mutex<Option<Uuid>>, a: &str, b: &str) {
    for id in [a, b] {
        let drawer = session.default.store.get_drawer(id).unwrap().unwrap();
        let bitmap = (drawer.adjective_bitmap & !(63 << 6)) | (AdjectiveSensitivity::Restricted.raw_value() << 6);
        storage.row_store().update("drawers", BTreeMap::from([("adjectiveBitmap".to_owned(), TypedValue::Bitmap(bitmap))]),
            &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.to_owned()))).unwrap();
    }
    *failed.lock().unwrap() = Some(Uuid::parse_str(a).unwrap());
    session.unlock("restricted");
}

pub(super) fn endpoint_fixture(proposed: bool) -> (SelectedV2Session, Arc<dyn Storage>, String, String, String) {
    let (session, storage, failed) = fixture_session();
    let a = filed_memory(&session, "Failed endpoint", "grant-endpoints");
    let b = filed_memory(&session, "Passing endpoint", "grant-endpoints");
    let c = filed_memory(&session, "Normal endpoint", "grant-endpoints");
    for target in [&a, &b] {
        let reply = session.call("moot_link_memories", &args(json!({"from_id": c, "to_id": target, "relationship": "references", "proposed": proposed}))).unwrap();
        assert_eq!(reply["isError"], false, "{reply}");
    }
    arm_grant(&session, storage.as_ref(), &failed, &a, &b);
    (session, storage, a, b, c)
}

pub(super) fn assert_endpoint_audits(storage: &dyn Storage, a: &str, b: &str) {
    for (id, count) in [(a, 0), (b, 1)] {
        let events = storage.audit_log().events_for_row(Uuid::parse_str(id).unwrap()).unwrap();
        assert_eq!(events.iter().filter(|event| event.verb == UnifiedAuditVerb::SensitivityReadUnderGrant.raw_value()).count(), count);
    }
}

