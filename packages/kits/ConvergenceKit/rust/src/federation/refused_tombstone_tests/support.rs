//! Setup for `refused_tombstone_tests`: the storage double that refuses or
//! fails `items` writes, and the record builders.

use super::*;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::{ColumnDeclaration, ColumnType, IsolationLevel, OrderClause, RowHandle, RowStore,
    SchemaDeclaration, Storage, StorageError, StoragePredicate, StorageResult, StorageRow, StorageTransaction,
    TableDeclaration, TypedValue};
use std::collections::BTreeMap;

/// Which sync-tagged operation on `items` the wrapper fails.
#[derive(Clone, Copy, Debug)]
pub(super) enum Fails {
    /// `delete_sync`: the tombstone arms.
    Deletes,
    /// `upsert_sync` and `insert_sync`: the insert and update arms.
    Writes,
}

/// A storage whose sync-tagged `fails` operation on `items` always fails
/// with `failure`, on the storage and inside its transactions; everything
/// else forwards to `inner`. `transient` picks a busy-database failure
/// instead of a refusal.
pub(super) struct RefusingStorage { pub(super) inner: Arc<dyn Storage>, pub(super) fails: Fails, pub(super) transient: bool }
struct RefusingRows { inner: Arc<dyn RowStore>, fails: Fails, transient: bool }
struct RefusingTransaction<'a> { inner: &'a dyn StorageTransaction, fails: Fails, transient: bool }

impl RefusingRows {
    /// The injected failure when `table` is `items` and `op` is the failing operation.
    fn check(&self, t: &str, op: Fails) -> StorageResult<()> {
        let hit = matches!((self.fails, op), (Fails::Deletes, Fails::Deletes) | (Fails::Writes, Fails::Writes));
        if t == "items" && hit { Err(failure(self.transient)) } else { Ok(()) }
    }
}

fn failure(transient: bool) -> StorageError {
    if transient { StorageError::BackendError { underlying: "database is locked".into() } }
    else { StorageError::ConstraintViolation { detail: "refused by the storage".into() } }
}

impl RowStore for RefusingRows {
    fn insert(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { self.inner.insert(t, v) }
    fn upsert(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> {
        self.inner.upsert(t, v, c)
    }
    fn update(&self, t: &str, v: BTreeMap<String, TypedValue>, p: &StoragePredicate) -> StorageResult<usize> {
        self.inner.update(t, v, p)
    }
    fn delete(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> { self.inner.delete(t, p) }
    fn insert_sync(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.check(t, Fails::Writes)?;
        self.inner.insert_sync(t, v)
    }
    fn upsert_sync(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> {
        self.check(t, Fails::Writes)?;
        self.inner.upsert_sync(t, v, c)
    }
    // Fails on the application table only; the engine's side tables (the
    // skew queue's own cleanup) delete normally.
    fn delete_sync(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> {
        self.check(t, Fails::Deletes)?;
        self.inner.delete_sync(t, p)
    }
    fn query(&self, t: &str, p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>)
        -> StorageResult<Vec<StorageRow>> { self.inner.query(t, p, o, l, f) }
    fn count(&self, t: &str, p: Option<&StoragePredicate>) -> StorageResult<usize> { self.inner.count(t, p) }
}

impl StorageTransaction for RefusingTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(RefusingRows { inner: self.inner.row_store(), fails: self.fails, transient: self.transient })
    }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> { self.inner.audit_log() }
}

impl Storage for RefusingStorage {
    fn configuration(&self) -> &persistence_kit::EstateConfiguration { self.inner.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(RefusingRows { inner: self.inner.row_store(), fails: self.fails, transient: self.transient })
    }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn persistence_kit::StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<persistence_kit::SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old, new)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    // A wrapper forwards both: their defaults answer `FeatureGated`.
    fn table_exists(&self, name: &str) -> StorageResult<bool> { self.inner.table_exists(name) }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing(schema) }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing_for_upgrade(schema) }
    fn transaction(&self, isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        let (fails, transient) = (self.fails, self.transient);
        self.inner.transaction(isolation, &mut |txn| block(&RefusingTransaction { inner: txn, fails, transient }))
    }
}

pub(super) fn storage() -> Arc<dyn Storage> {
    let s = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    s.open(&SchemaDeclaration::new("refused-test-kit", 1, vec![TableDeclaration::new("items",
        vec![ColumnDeclaration::new("id", ColumnType::Uuid), ColumnDeclaration::new("note", ColumnType::Text)],
        vec!["id".to_string()])])).expect("open items schema");
    ensure_fed_sync_meta_table(&*s).expect("ensure_fed_sync_meta_table");
    s
}

pub(super) fn upsert(row_id: Uuid, at: i64) -> SyncRecord {
    let values = BTreeMap::from([("id".to_string(), TypedValue::Uuid(row_id)),
        ("note".to_string(), TypedValue::Text("kept".into()))]);
    SyncRecord::new("items", SyncEventKind::Update, row_id, Some(SyncValueMap::from_typed(values)),
        HLC { physical_time: at, logical_count: 0, node_id: 1 }, 1, "refused-test-kit")
}
