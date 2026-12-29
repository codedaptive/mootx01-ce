use convergence_kit::fed_sync_schema_declaration;
use convergence_kit_schema_migrations::ConvergenceKitSchemaUpgrade;
use persistence_kit::{
    AuditLog, BackendConfiguration, BlobStore, ColumnDeclaration, EstateConfiguration, IsolationLevel, RowStore,
    SchemaDeclaration, SchemaKitRenameOutcome, SchemaLadderBase, SchemaLedgerVersion, SqliteStorage, Storage,
    StorageObserver, StorageResult, StorageTransaction, TableDeclaration, TypedValue,
};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use uuid::Uuid;

pub const FED_TABLES: [&str; 7] = [
    "_fed_sync_meta",
    "_fed_sync_meta_cols",
    "_fed_pending_skew",
    "_fed_identity",
    "_fed_outbox",
    "_fed_peers",
    "_fed_outbound_fence",
];

/// The upgrade outcome for `kit_id`.
pub fn outcome(kit_id: &str, stored_version: i32, reached_version: i32) -> ConvergenceKitSchemaUpgrade {
    ConvergenceKitSchemaUpgrade { kit_id: kit_id.to_string(), stored_version, reached_version }
}

/// `storage` with the application schema (`TestApp` v1, `items`) open.
pub fn opened<S: Storage>(storage: S) -> S {
    let items = TableDeclaration::new(
        "items",
        vec![ColumnDeclaration::uuid("id"), ColumnDeclaration::text("title")],
        vec!["id".to_string()],
    );
    storage.open(&SchemaDeclaration::new("TestApp", 1, vec![items])).expect("open the application schema");
    storage
}

/// Plants the Federation side schema at version 7 (every table but
/// `_fed_outbound_fence`) on a store new to it, with one queued `_fed_outbox` row.
pub fn plant_v7<S: Storage + ?Sized>(storage: &S) {
    let current = fed_sync_schema_declaration();
    let tables = current.tables.into_iter().filter(|table| table.name != "_fed_outbound_fence").collect();
    storage.migrate(&SchemaDeclaration::new(current.kit_id, 7, tables)).expect("plant the v7 shape");
    let row = BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(Uuid::new_v4())),
        ("table_name".to_string(), TypedValue::Text("items".to_string())),
        ("row_key".to_string(), TypedValue::Text(Uuid::new_v4().to_string())),
        ("payload".to_string(), TypedValue::Blob(vec![1])),
        ("enqueued_at".to_string(), TypedValue::Text("2026-01-01T00:00:00Z".to_string())),
    ]);
    storage.row_store().insert("_fed_outbox", row).expect("plant the queued entry");
}

/// A scratch directory holding one SQLite estate file. It is removed when the test ends.
pub struct Scratch(PathBuf);

impl Scratch {
    pub fn create() -> Self {
        let dir = std::env::temp_dir().join(format!("cvk-upgrade-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).expect("create the scratch directory");
        Scratch(dir)
    }

    /// A new SQLite estate in this directory.
    pub fn sqlite(&self) -> SqliteStorage {
        let path = self.0.join("estate.sqlite").to_string_lossy().into_owned();
        let backend = BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 };
        SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(), backend)).expect("open the SQLite estate")
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub struct Recorder {
    inner: Arc<dyn Storage>,
    calls: Mutex<Vec<String>>,
}

impl Recorder {
    pub fn new(inner: Arc<dyn Storage>) -> Self {
        Recorder { inner, calls: Mutex::new(Vec::new()) }
    }

    pub fn calls(&self) -> Vec<String> {
        self.calls.lock().expect("recorder log").clone()
    }

    fn saw(&self, call: impl Into<String>) -> &dyn Storage {
        self.calls.lock().expect("recorder log").push(call.into());
        self.inner.as_ref()
    }
}

impl Storage for Recorder {
    fn configuration(&self) -> &EstateConfiguration { self.saw("configuration").configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> { self.saw("row_store").row_store() }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.saw("blob_store").blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.saw("audit_log").audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.saw("observer").observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.saw("open").open(schema) }
    fn close(&self) -> StorageResult<()> { self.saw("close").close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.saw("current_schema_version").current_schema_version() }
    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> {
        self.saw(format!("current_schema_version_for({kit_id})")).current_schema_version_for(kit_id)
    }
    fn schema_ledger_version_for(&self, kit_id: &str) -> StorageResult<SchemaLedgerVersion> {
        self.saw(format!("schema_ledger_version_for({kit_id})")).schema_ledger_version_for(kit_id)
    }
    fn table_exists(&self, name: &str) -> StorageResult<bool> { self.saw("table_exists").table_exists(name) }
    fn has_no_tables(&self) -> StorageResult<bool> { self.saw("has_no_tables").has_no_tables() }
    fn schema_ladder_base(&self) -> Option<SchemaLadderBase<'_>> { self.inner.schema_ladder_base() }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.saw("open_existing").open_existing(schema)
    }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open_existing_for_upgrade(schema)
    }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.saw("rename_schema_kit").rename_schema_kit(old, new)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.saw("migrate").migrate(schema) }
    fn transaction(&self, isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> {
        self.saw("transaction").transaction(isolation, block)
    }
}

