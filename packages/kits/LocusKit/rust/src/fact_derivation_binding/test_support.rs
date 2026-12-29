use std::sync::{Arc, Mutex};

use super::FactDerivationBindingStore;
use crate::fact_enumeration::FactCanonicalValueStore;
use crate::recall_rating::recall_ratings_schema;
use persistence_kit::*;
use uuid::Uuid;

pub(super) const NOW: i64 = 1_700_000_000_000;

pub(super) fn side_kit_ids() -> Vec<String> {
    vec![
        FactDerivationBindingStore::schema_declaration().kit_id,
        FactCanonicalValueStore::schema_declaration().kit_id,
        recall_ratings_schema().kit_id,
    ]
}

pub(super) fn sqlite_at(path: &str) -> Arc<dyn Storage> {
    Arc::new(SqliteStorage::new(EstateConfiguration::new(
        Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 },
    )).expect("open sqlite storage"))
}

pub(super) struct Recording {
    inner: Arc<dyn Storage>,
    attached: Mutex<Vec<String>>,
    migrations: Mutex<Vec<String>>,
    has_no_tables_calls: Mutex<usize>,
}

impl Recording {
    pub(super) fn over(inner: Arc<dyn Storage>) -> Arc<Self> {
        Arc::new(Recording {
            inner,
            attached: Mutex::default(),
            migrations: Mutex::default(),
            has_no_tables_calls: Mutex::default(),
        })
    }
    pub(super) fn has_no_tables_calls(&self) -> usize { *self.has_no_tables_calls.lock().unwrap() }
    pub(super) fn migrations(&self) -> Vec<String> { self.migrations.lock().unwrap().clone() }
    pub(super) fn attached(&self) -> Vec<String> { self.attached.lock().unwrap().clone() }
}

impl Storage for Recording {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> { self.inner.row_store() }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.attached.lock().unwrap().push(schema.kit_id.clone());
        self.inner.open_existing(schema)
    }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing_for_upgrade(schema) }
    fn database_has_user_tables(&self) -> StorageResult<bool> { self.inner.database_has_user_tables() }
    fn table_exists(&self, name: &str) -> StorageResult<bool> { self.inner.table_exists(name) }
    fn has_no_tables(&self) -> StorageResult<bool> {
        *self.has_no_tables_calls.lock().unwrap() += 1;
        self.inner.has_no_tables()
    }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> { self.inner.current_schema_version_for(kit_id) }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> { self.inner.rename_schema_kit(old, new) }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.migrations.lock().unwrap().push(schema.kit_id.clone());
        self.inner.migrate(schema)
    }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        self.inner.transaction(isolation, block)
    }
}
