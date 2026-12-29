use std::sync::{Arc, Mutex};
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::*;
use uuid::Uuid;

pub struct ScriptedStorage {
    pub(crate) config: EstateConfiguration,
    pub version: i32,
    pub empty: bool,
    calls: Mutex<Vec<String>>,
}

impl ScriptedStorage {
    pub fn new(version: i32, empty: bool) -> Self {
        Self {
            config: EstateConfiguration::new(Uuid::nil(), BackendConfiguration::InMemory),
            version,
            empty,
            calls: Mutex::new(Vec::new()),
        }
    }
    pub fn calls(&self) -> Vec<String> { self.calls.lock().unwrap().clone() }
    fn note(&self, call: String) { self.calls.lock().unwrap().push(call); }
}

impl Storage for ScriptedStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.note("configuration".into());
        &self.config
    }
    fn row_store(&self) -> Arc<dyn RowStore> { panic!("unexpected row store access") }
    fn blob_store(&self) -> Arc<dyn BlobStore> { panic!("unexpected blob store access") }
    fn audit_log(&self) -> Arc<dyn AuditLog> { panic!("unexpected audit access") }
    fn observer(&self) -> Arc<dyn StorageObserver> { panic!("unexpected observer access") }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.note(format!("open:{}:{}:{}", schema.kit_id, schema.version, schema.migrations.len()));
        Ok(())
    }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.note(format!("open_existing:{}:{}:{}", schema.kit_id, schema.version, schema.migrations.len()));
        Ok(())
    }
    fn close(&self) -> StorageResult<()> { panic!("unexpected close") }
    fn current_schema_version(&self) -> StorageResult<i32> { panic!("unexpected global version read") }
    fn current_schema_version_for(&self, kit: &str) -> StorageResult<i32> {
        self.note(format!("version:{kit}"));
        Ok(self.version)
    }
    fn has_no_tables(&self) -> StorageResult<bool> {
        self.note("has_no_tables".into());
        Ok(self.empty)
    }
    fn rename_schema_kit(&self, _: &str, _: &str) -> StorageResult<SchemaKitRenameOutcome> {
        panic!("unexpected rename")
    }
    fn migrate(&self, _: &SchemaDeclaration) -> StorageResult<()> {
        self.note("migrate".into());
        Ok(())
    }
    fn transaction(&self, _: IsolationLevel, _: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        self.note("transaction".into());
        panic!("unexpected transaction")
    }
}
