use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use convergence_kit::test_support::{wait_for_observer_drain, FederationDrainMarker,
    DEFAULT_OBSERVER_DRAIN_TIMEOUT};
use convergence_kit::{ColumnHLCMap, ConflictPolicy, FederationRelay, FederationSyncEngine,
    HyperplaneFamilySpec, LocalIdentity, PackedHLC, SyncEngine, SyncEventKind, SyncManifest,
    SyncRecord, SyncValueMap, SyncedTable};
use persistence_kit::{inmemory::InMemoryStorage, BackendConfiguration, Column, ColumnDeclaration, ColumnType,
    EstateConfiguration, SchemaDeclaration, SqliteStorage, Storage, StoragePredicate,
    TableDeclaration, TypedValue, deterministic_row_key, IsolationLevel, OrderClause, RowHandle,
    RowStore, StorageError, StorageResult, StorageRow, StorageTransaction};
use substrate_types::hlc::HLC;
use uuid::Uuid;

pub(super) struct Estate {
    pub(super) storage: Arc<dyn Storage>,
    pub(super) dir: Option<PathBuf>,
}
impl Drop for Estate {
    fn drop(&mut self) {
        if let Some(dir) = &self.dir { let _ = std::fs::remove_dir_all(dir); }
    }
}
fn schema() -> SchemaDeclaration {
    SchemaDeclaration::new("test-kit", 1, vec![TableDeclaration::new("items", vec![
        ColumnDeclaration::new("id", ColumnType::Text),
        ColumnDeclaration::new("title", ColumnType::Text),
        ColumnDeclaration::new("body", ColumnType::Text),
        ColumnDeclaration::new("sealed", ColumnType::Blob),
        ColumnDeclaration::new("score", ColumnType::Int),
    ], vec!["id".into()])])
}
pub(super) fn sqlite_estate(schema: SchemaDeclaration) -> Estate {
    let dir = std::env::temp_dir().join(format!("update-body-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let db = Arc::new(SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: dir.join("estate.sqlite").to_string_lossy().into_owned(), busy_timeout_secs: 5.0 })).unwrap());
    db.open(&schema).unwrap();
    Estate { storage: db, dir: Some(dir) }
}
pub(super) fn estate() -> Estate { sqlite_estate(schema()) }
pub(super) fn memory_estate() -> Estate {
    let db = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    db.open(&schema()).unwrap();
    Estate { storage: db, dir: None }
}
pub(super) struct ReadFaultStorage { pub(super) inner: Arc<dyn Storage>, pub(super) hits: Arc<AtomicUsize> }
struct ReadFaultTransaction<'a> { inner: &'a dyn StorageTransaction, hits: Arc<AtomicUsize> }
struct ReadFaultRows { inner: Arc<dyn RowStore>, hits: Arc<AtomicUsize> }

impl RowStore for ReadFaultRows {
    fn insert(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { self.inner.insert(t, v) }
    fn upsert(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> { self.inner.upsert(t, v, c) }
    fn update(&self, t: &str, v: BTreeMap<String, TypedValue>, p: &StoragePredicate) -> StorageResult<usize> { self.inner.update(t, v, p) }
    fn delete(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> { self.inner.delete(t, p) }
    fn insert_sync(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { self.inner.insert_sync(t, v) }
    fn upsert_sync(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> { self.inner.upsert_sync(t, v, c) }
    fn delete_sync(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> { self.inner.delete_sync(t, p) }
    fn query(&self, t: &str, p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        if t == "items" {
            self.hits.fetch_add(1, Ordering::SeqCst);
            return Err(StorageError::ConstraintViolation { detail: "held-row read fault".into() });
        }
        self.inner.query(t, p, o, l, f)
    }
    fn count(&self, t: &str, p: Option<&StoragePredicate>) -> StorageResult<usize> { self.inner.count(t, p) }
}
impl StorageTransaction for ReadFaultTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> { Arc::new(ReadFaultRows { inner: self.inner.row_store(), hits: self.hits.clone() }) }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> { self.inner.audit_log() }
}
impl Storage for ReadFaultStorage {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> { self.inner.row_store() }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn persistence_kit::StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<persistence_kit::SchemaKitRenameOutcome> { self.inner.rename_schema_kit(old, new) }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn table_exists(&self, name: &str) -> StorageResult<bool> { self.inner.table_exists(name) }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing(schema) }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing_for_upgrade(schema) }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        self.inner.transaction(isolation, &mut |txn| block(&ReadFaultTransaction { inner: txn, hits: self.hits.clone() }))
    }
}

pub(super) fn manifest(policy: ConflictPolicy, exclude: bool) -> SyncManifest {
    let mut table = SyncedTable::new("items", "id").with_conflict_policy(policy);
    if exclude { table.excluded_columns.insert("score".into()); }
    SyncManifest::new("test-kit", 1, "zone-test", vec![table])
}
pub(super) fn pair(a: &Estate, b: &Estate, policy: ConflictPolicy) -> (FederationSyncEngine, FederationSyncEngine) {
    let relay = Arc::new(FederationRelay::new());
    let mut sender = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay.clone());
    let mut receiver = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay);
    sender.enable(manifest(policy, false), a.storage.clone()).unwrap();
    receiver.enable(manifest(policy, false), b.storage.clone()).unwrap();
    sender.pair(&receiver, HyperplaneFamilySpec::new(7)).unwrap();
    receiver.pair(&sender, HyperplaneFamilySpec::new(7)).unwrap();
    (sender, receiver)
}
pub(super) fn values(id: &str, title: &str, body: &str) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([("id".into(), TypedValue::Text(id.into())),
        ("title".into(), TypedValue::Text(title.into())),
        ("body".into(), TypedValue::Text(body.into())),
        ("sealed".into(), TypedValue::Blob(vec![0, 255, 7])),
        ("score".into(), TypedValue::Int(42))])
}
pub(super) fn record(id: &str, title: &str, body: &str, time: i64, cols: Option<&[(&str, i64)]>) -> SyncRecord {
    let mut result = SyncRecord::new("items", SyncEventKind::Update, deterministic_row_key(id),
        Some(SyncValueMap::from_typed(values(id, title, body))), HLC::new(time, 0, 1), 1, "test-kit");
    result.column_hlcs = cols.map(|cols| ColumnHLCMap { entries: cols.iter().map(|(k, t)|
        (k.to_string(), PackedHLC::from(HLC::new(*t, 0, 1)))).collect() });
    result
}
pub(super) fn rows(e: &Estate, table: &str) -> Vec<BTreeMap<String, TypedValue>> {
    e.storage.row_store().query(table, None, &[], None, None).unwrap().into_iter().map(|row| row.values).collect()
}
pub(super) fn deliver(sender: &mut FederationSyncEngine, receiver: &mut FederationSyncEngine, record: SyncRecord) -> convergence_kit::SyncReceipt {
    sender.enqueue(record).unwrap(); sender.push().unwrap(); receiver.pull().unwrap()
}
pub(super) fn meta(e: &Estate) -> BTreeMap<String, HLC> {
    rows(e, "_fed_sync_meta_cols").into_iter().map(|row| {
        let TypedValue::Text(name) = &row["column_name"] else { panic!("column name") };
        let TypedValue::Blob(wire) = &row["col_hlc_wire"] else { panic!("column HLC") };
        (name.clone(), HLC::from_wire_bytes(wire).unwrap())
    }).collect()
}
pub(super) fn outbound(e: &Estate, title: &str) -> SyncRecord {
    // The drain uses the push-eligible table list, shared by every caller's manifest.
    wait_for_observer_drain(&e.storage, &manifest(ConflictPolicy::FieldLevelLWW, false),
        &[FederationDrainMarker::new("items", "id",
            values(&Uuid::new_v4().to_string(), "observer-drain-marker", "marker"))],
        DEFAULT_OBSERVER_DRAIN_TIMEOUT).expect("drain the items observer before reading the outbox");
    for row in rows(e, "_fed_outbox") {
        if let Some(TypedValue::Blob(bytes)) = row.get("payload") {
            let record: SyncRecord = serde_json::from_slice(bytes).unwrap();
            if record.values.clone().unwrap().into_typed().unwrap().get("title") == Some(&TypedValue::Text(title.into())) { return record; }
        }
    }
    panic!("drained observer did not produce an outbox record with title {title:?}");
}
pub(super) fn update(e: &Estate, id: &str, column: &str, value: &str) {
    e.storage.row_store().update("items", BTreeMap::from([(column.into(), TypedValue::Text(value.into()))]),
        &StoragePredicate::Eq(Column::new("items", "id"), TypedValue::Text(id.into()))).unwrap();
}
pub(super) fn columns(record: &SyncRecord) -> BTreeSet<String> {
    record.column_hlcs.as_ref().unwrap().entries.keys().cloned().collect()
}
