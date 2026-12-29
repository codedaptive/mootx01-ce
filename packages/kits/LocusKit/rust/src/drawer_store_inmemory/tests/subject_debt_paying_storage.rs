use super::subject_debt_paying_rows::PagingRows;
use super::*;
use persistence_kit::audit_log::AuditLog;
use persistence_kit::blob_store::BlobStore;
use persistence_kit::error::StorageResult;
use persistence_kit::observer::StorageObserver;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::storage::{EstateConfiguration, SchemaKitRenameOutcome};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};

pub(super) struct PagingStorage {
    pub(super) inner: Arc<InMemoryStorage>,
    pub(super) armed: Arc<AtomicBool>,
    pub(super) reads: Arc<AtomicUsize>,
    pub(super) target: String,
}

impl Storage for PagingStorage {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(PagingRows {
            inner: self.inner.row_store(),
            armed: self.armed.clone(),
            reads: self.reads.clone(),
            target: self.target.clone(),
        })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn has_no_tables(&self) -> StorageResult<bool> { self.inner.has_no_tables() }
    fn current_schema_version_for(&self, kit: &str) -> StorageResult<i32> { self.inner.current_schema_version_for(kit) }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old, new)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn persistence_kit::storage::StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        self.inner.transaction(isolation, block)
    }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing(schema) }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing_for_upgrade(schema) }
    fn database_has_user_tables(&self) -> StorageResult<bool> { self.inner.database_has_user_tables() }
}

pub(super) fn subject_debt_paying_storage(count: usize, target: usize, corrupt: usize) -> (DrawerStoreCore, Vec<String>) {
    let inner = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let armed = Arc::new(AtomicBool::new(false));
    let ids: Vec<_> = (0..count).map(|i| tid(&format!("paging-{i}"))).collect();
    let storage = Arc::new(PagingStorage {
        inner: inner.clone(),
        armed: armed.clone(),
        reads: Arc::new(AtomicUsize::new(0)),
        target: ids[target].clone(),
    });
    let store = DrawerStoreCore::open_over(storage, NOW, None, false).unwrap();
    let drawer = sample_drawer(&ids[0], "w", "r", "fixture");
    store.add_drawer(&drawer, NOW).unwrap();
    let rows = inner.row_store();
    let template = rows.query(T_DRAWERS, None, &[], None, None).unwrap().remove(0).values;
    for (i, id) in ids.iter().enumerate() {
        let mut values = template.clone();
        values.insert("id".into(), TypedValue::Text(id.clone()));
        values.insert("eventTime".into(), TypedValue::Timestamp(NOW + i64::try_from(i).unwrap()));
        if i == corrupt {
            values.insert("lineageID".into(), TypedValue::Text("not-a-uuid".into()));
        }
        if i == 0 {
            let predicate = StoragePredicate::Eq(Column::new(T_DRAWERS, "id"), TypedValue::Text(id.clone()));
            rows.update(T_DRAWERS, values, &predicate).unwrap();
        } else {
            rows.insert(T_DRAWERS, values).unwrap();
        }
    }
    armed.store(true, Ordering::SeqCst);
    (store, ids)
}
