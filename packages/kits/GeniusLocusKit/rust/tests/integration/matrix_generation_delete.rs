use genius_locus_kit::matrix::{MatrixCalibrationOutcome, MatrixFieldCell, MatrixRecordError, MatrixRecordStore, MatrixTier};
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::*;
use std::collections::{BTreeMap, HashSet};
use std::sync::{atomic::AtomicBool, Arc, Mutex};
use uuid::Uuid;

fn setup() -> (Arc<dyn Storage>, MatrixRecordStore, String, AtomicBool) {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store = MatrixRecordStore::new(storage.clone());
    store.prepare().unwrap();
    (storage, store, Uuid::new_v4().to_string(), AtomicBool::new(false))
}

fn tier(entries: usize, count: i64) -> MatrixTier {
    let mut tier = MatrixTier::new();
    for i in 0..entries {
        tier.field_presence.insert(MatrixFieldCell::new(format!("field-{i:04}"), 0), count);
    }
    tier.live_row_count = count;
    tier
}

fn counts(storage: &dyn Storage, id: &str, generation: &str) -> (usize, usize) {
    let count = |table| {
        let predicate = StoragePredicate::And(vec![
            StoragePredicate::Eq(Column::new(table, "estate_id"), TypedValue::Text(id.to_lowercase())),
            StoragePredicate::Eq(Column::new(table, "generation"), TypedValue::Text(generation.into())),
        ]);
        storage.row_store().count(table, Some(&predicate)).unwrap()
    };
    (count("matrix_cells"), count("matrix_generations"))
}

fn stage(store: &MatrixRecordStore, id: &str, generation: &str, tier: &MatrixTier, cancel: &AtomicBool) {
    store.stage(id, tier, generation, 1000, 1000, cancel).unwrap();
}

#[test]
fn publish_retires_replaced_generation() {
    let (storage, store, id, cancel) = setup();
    let other = Uuid::new_v4().to_string();
    let first = tier(2, 3);
    let second = tier(1, 7);
    store.record_calibration(&id, "model", 0.8, MatrixCalibrationOutcome::Success, 180.0).unwrap();
    let calibration = store.load_calibration(&id).unwrap();
    stage(&store, &id, "gen1", &first, &cancel);
    store.publish(&id, "gen1", None, None, &cancel).unwrap();
    stage(&store, &other, "gen1", &first, &cancel);
    store.publish(&other, "gen1", None, None, &cancel).unwrap();
    stage(&store, &id, "gen2", &second, &cancel);
    assert_eq!(counts(storage.as_ref(), &id, "gen1"), (2, 1));
    assert_eq!(counts(storage.as_ref(), &other, "gen1"), (2, 1));
    store.publish(&id, "gen2", Some("gen1"), None, &cancel).unwrap();
    assert_eq!(counts(storage.as_ref(), &id, "gen1"), (0, 0));
    assert_eq!(store.load(&id, 1000).unwrap(), Some(second));
    assert_eq!(counts(storage.as_ref(), &other, "gen1"), (2, 1));
    assert_eq!(store.load_calibration(&id).unwrap(), calibration);
}

// Runs the hook once, after the first matrix_cells page is read, so a publish lands between pages.
struct HookRows {
    inner: Arc<dyn RowStore>,
    hook: Arc<Mutex<Option<Box<dyn FnOnce() + Send>>>>,
}

impl RowStore for HookRows {
    fn insert(&self, table: &str, values: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.inner.insert(table, values)
    }
    fn upsert(&self, table: &str, values: BTreeMap<String, TypedValue>, columns: &[String]) -> StorageResult<RowHandle> {
        self.inner.upsert(table, values, columns)
    }
    fn update(&self, table: &str, values: BTreeMap<String, TypedValue>, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.update(table, values, predicate)
    }
    fn delete(&self, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
        self.inner.delete(table, predicate)
    }
    fn query(&self, table: &str, predicate: Option<&StoragePredicate>, order: &[OrderClause], limit: Option<usize>, offset: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        let rows = self.inner.query(table, predicate, order, limit, offset)?;
        if table == "matrix_cells" {
            if let Some(hook) = self.hook.lock().unwrap().take() { hook(); }
        }
        Ok(rows)
    }
    fn count(&self, table: &str, predicate: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.inner.count(table, predicate)
    }
}

struct HookStorage {
    inner: Arc<dyn Storage>,
    hook: Arc<Mutex<Option<Box<dyn FnOnce() + Send>>>>,
}

impl Storage for HookStorage {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(HookRows { inner: self.inner.row_store(), hook: self.hook.clone() })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn has_no_tables(&self) -> StorageResult<bool> { self.inner.has_no_tables() }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old, new)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        self.inner.transaction(isolation, block)
    }
}

#[test]
fn reader_opened_before_publish_gets_truncated_error() {
    let (storage, store, id, cancel) = setup();
    let first = tier(257, 3);
    stage(&store, &id, "gen1", &first, &cancel);
    store.publish(&id, "gen1", None, None, &cancel).unwrap();
    stage(&store, &id, "gen2", &tier(1, 7), &cancel);
    let publisher = MatrixRecordStore::new(storage.clone());
    let publish_id = id.clone();
    let hook = Box::new(move || {
        publisher.publish(&publish_id, "gen2", Some("gen1"), None, &AtomicBool::new(false)).unwrap();
    });
    let reader = MatrixRecordStore::new(Arc::new(HookStorage { inner: storage, hook: Arc::new(Mutex::new(Some(hook))) }));
    let result = reader.load_generation(&id, "gen1", 1000);
    assert!(matches!(result, Err(MatrixRecordError::Corrupt(ref d)) if d == "truncated matrix generation"), "expected truncated error, got {result:?}");
}

#[test]
fn reader_finished_before_publish_keeps_complete_tier() {
    let (_, store, id, cancel) = setup();
    let first = tier(257, 3);
    stage(&store, &id, "gen1", &first, &cancel);
    store.publish(&id, "gen1", None, None, &cancel).unwrap();
    stage(&store, &id, "gen2", &tier(1, 7), &cancel);
    let read = store.load_generation(&id, "gen1", 1000).unwrap();
    store.publish(&id, "gen2", Some("gen1"), None, &cancel).unwrap();
    assert_eq!(read, first);
}

#[test]
fn publish_guard_failure_deletes_nothing() {
    let (storage, store, id, cancel) = setup();
    stage(&store, &id, "gen1", &tier(2, 3), &cancel);
    store.publish(&id, "gen1", None, None, &cancel).unwrap();
    stage(&store, &id, "gen2", &tier(1, 7), &cancel);
    assert_eq!(counts(storage.as_ref(), &id, "gen1"), (2, 1));
    assert!(store.publish(&id, "gen2", Some("not-the-active"), None, &cancel).is_err());
    assert_eq!(counts(storage.as_ref(), &id, "gen1"), (2, 1));
    assert!(store.publish(&id, "missing", Some("gen1"), None, &cancel).is_err());
    assert_eq!(counts(storage.as_ref(), &id, "gen1"), (2, 1));
    assert_eq!(counts(storage.as_ref(), &id, "gen2"), (1, 1));
}

#[test]
fn prune_removes_unkept_generations_and_spares_active() {
    let (storage, store, id, cancel) = setup();
    stage(&store, &id, "gen1", &tier(2, 3), &cancel);
    store.publish(&id, "gen1", None, None, &cancel).unwrap();
    stage(&store, &id, "gen2", &tier(1, 7), &cancel);
    stage(&store, &id, "gen3", &tier(1, 9), &cancel);
    assert_eq!(counts(storage.as_ref(), &id, "gen2"), (1, 1));
    assert_eq!(counts(storage.as_ref(), &id, "gen3"), (1, 1));
    store.prune(&id, &HashSet::new(), &cancel).unwrap();
    assert_eq!(counts(storage.as_ref(), &id, "gen1"), (2, 1));
    assert_eq!(counts(storage.as_ref(), &id, "gen2"), (0, 0));
    assert_eq!(counts(storage.as_ref(), &id, "gen3"), (0, 0));
}
