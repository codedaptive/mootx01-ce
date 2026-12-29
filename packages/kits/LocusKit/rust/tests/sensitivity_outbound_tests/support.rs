//! Shared by the outbound sensitivity tests: the receive timings, the shared vector reader,
//! the scripted observer and storage, the held-rows store, the in-memory and SQLite fixtures,
//! and the receive and shape assertions. Over 150 lines: the folder's one support file, holding
//! three whole trait impls (`StorageObserver`, `Storage`, `RowStore`) that several test files use.

use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashSet;
use std::collections::VecDeque;
use std::sync::mpsc::channel;
use std::sync::mpsc::Receiver;
use std::sync::mpsc::RecvTimeoutError;
use std::sync::mpsc::Sender;
use std::sync::Arc;
use std::sync::Mutex;
use std::time::Duration;
use crate::scratch::ScratchDir;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::schema::ColumnDeclaration;
use persistence_kit::schema::SchemaDeclaration;
use persistence_kit::schema::TableDeclaration;
use persistence_kit::*;
use serde_json::Value;
use substrate_types::hlc::HLC;
use uuid::Uuid;

/// A receive that waits for an event the test expects.
pub(super) const WAIT: Duration = Duration::from_millis(1000);
/// How long an absence check listens.
const QUIET: Duration = Duration::from_millis(150);
pub(super) const RESTRICTED: i64 = 32 << 6;
pub(super) const ELEVATED: i64 = 16 << 6;

pub(super) fn vector() -> Value {
    serde_json::from_str(include_str!("../../../Tests/Conformance/sensitivity_ceiling_v1.json")).expect("shared ceiling vector")
}

pub(super) fn tables(vector: &Value) -> Vec<String> {
    vector["tables"].as_array().expect("tables").iter().map(|t| t.as_str().expect("table").to_string()).collect()
}

pub(super) fn events(list: &[StorageEvent]) -> BTreeSet<StorageEvent> { list.iter().copied().collect() }

pub(super) fn every_event() -> BTreeSet<StorageEvent> { events(&[StorageEvent::Insert, StorageEvent::Update, StorageEvent::Delete]) }

/// A row's values: its id as lower-case UUID text and, when given, its bitmap.
pub(super) fn row(key: Uuid, bits: Option<i64>) -> BTreeMap<String, TypedValue> {
    let mut values = BTreeMap::from([("id".to_string(), TypedValue::Text(key.to_string()))]);
    if let Some(bits) = bits {
        values.insert("adjectiveBitmap".to_string(), TypedValue::Bitmap(bits));
    }
    values
}

/// A change as a backend emits it, with an HLC and changed columns so a
/// forwarded change can be told from a synthetic tombstone.
pub(super) fn change(table: &str, event: StorageEvent, key: Uuid, values: Option<BTreeMap<String, TypedValue>>) -> TableChange {
    TableChange {
        table: table.to_string(),
        event,
        row_key: Some(key),
        values,
        hlc: Some(HLC::new(1_700_000_000_000, 2, 3)),
        origin: ChangeOrigin::Local,
        changed_columns: Some(HashSet::from(["adjectiveBitmap".to_string()])),
    }
}

// MARK: - The scripted upstream

/// An observer whose `observe(table, _)` returns the next upstream queued for
/// that table, or an already-ended one when none is queued.
#[derive(Default)]
pub(super) struct ScriptedObserver {
    upstreams: Mutex<BTreeMap<String, VecDeque<Receiver<TableChange>>>>,
}

impl ScriptedObserver {
    /// Queue an upstream for the next `observe(table, _)`. Dropping the sender
    /// ends that upstream.
    pub(super) fn feed(&self, table: &str) -> Sender<TableChange> {
        let (tx, rx) = channel();
        self.upstreams.lock().unwrap().entry(table.to_string()).or_default().push_back(rx);
        tx
    }
}

impl StorageObserver for ScriptedObserver {
    fn observe(&self, table: &str, _events: BTreeSet<StorageEvent>) -> StorageResult<Receiver<TableChange>> {
        let queued = self.upstreams.lock().unwrap().get_mut(table).and_then(VecDeque::pop_front);
        Ok(queued.unwrap_or_else(|| channel().1))
    }
}

/// A storage that forwards to `inner` but observes through a
/// [`ScriptedObserver`], and reads rows from `rows` when given.
pub(super) struct ScriptedStorage {
    pub(super) inner: Arc<dyn Storage>,
    pub(super) rows: Option<Arc<dyn RowStore>>,
    pub(super) observer: Arc<ScriptedObserver>,
}

impl Storage for ScriptedStorage {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> { self.rows.clone().unwrap_or_else(|| self.inner.row_store()) }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.observer.clone() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn current_schema_version_for(&self, kit: &str) -> StorageResult<i32> { self.inner.current_schema_version_for(kit) }
    fn table_exists(&self, name: &str) -> StorageResult<bool> { self.inner.table_exists(name) }
    fn has_no_tables(&self) -> StorageResult<bool> { self.inner.has_no_tables() }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old, new)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        self.inner.transaction(isolation, block)
    }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing(schema) }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing_for_upgrade(schema) }
    fn database_has_user_tables(&self) -> StorageResult<bool> { self.inner.database_has_user_tables() }
}

/// A row store that holds fixed rows for one table, including ids a real store
/// will not write and batches for retraction. Writes are refused.
pub(super) struct HeldRows {
    pub(super) table: String,
    pub(super) rows: Vec<StorageRow>,
}

impl HeldRows {
    fn refused() -> StorageError { StorageError::FeatureGated { feature: "HeldRows writes".into() } }
    fn rows_of(&self, table: &str) -> Vec<StorageRow> { if table == self.table { self.rows.clone() } else { Vec::new() } }
}

impl RowStore for HeldRows {
    fn insert(&self, _: &str, _: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { Err(Self::refused()) }
    fn upsert(&self, _: &str, _: BTreeMap<String, TypedValue>, _: &[String]) -> StorageResult<RowHandle> { Err(Self::refused()) }
    fn update(&self, _: &str, _: BTreeMap<String, TypedValue>, _: &StoragePredicate) -> StorageResult<usize> { Err(Self::refused()) }
    fn delete(&self, _: &str, _: &StoragePredicate) -> StorageResult<usize> { Err(Self::refused()) }
    fn query(&self, t: &str, _: Option<&StoragePredicate>, _: &[OrderClause], _: Option<usize>, _: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        Ok(self.rows_of(t))
    }
    fn count(&self, t: &str, _: Option<&StoragePredicate>) -> StorageResult<usize> { Ok(self.rows_of(t).len()) }
}

/// An in-memory estate with the vector's six tables, under a scripted
/// observer. `storage` is what the wrapper is built over; `inner` is where the
/// test stores rows.
pub(super) struct Fixture {
    pub(super) inner: Arc<dyn Storage>,
    pub(super) observer: Arc<ScriptedObserver>,
    pub(super) storage: Arc<dyn Storage>,
}

pub(super) fn six_tables() -> Vec<TableDeclaration> {
    six_tables_with_id(ColumnDeclaration::text("id"))
}

/// The six tables with `id` declared as `id_column`.
pub(super) fn six_tables_with_id(id_column: ColumnDeclaration) -> Vec<TableDeclaration> {
    tables(&vector()).iter().map(|name| {
        let mut columns = vec![id_column.clone(), ColumnDeclaration::bitmap("adjectiveBitmap").nullable(),
                               ColumnDeclaration::bitmap("operationalBitmap").nullable()];
        if name == "kg_facts" { columns.push(ColumnDeclaration::text("sourceDrawerID").nullable()); }
        TableDeclaration::new(name, columns, vec!["id".to_string()])
    }).collect()
}

pub(super) fn fixture(rows: Option<Arc<dyn RowStore>>) -> Fixture {
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    inner.open(&SchemaDeclaration::new("SensitivityOutboundProbe", 1, six_tables())).expect("schema");
    let observer = Arc::new(ScriptedObserver::default());
    let storage: Arc<dyn Storage> = Arc::new(ScriptedStorage { inner: inner.clone(), rows, observer: observer.clone() });
    Fixture { inner, observer, storage }
}

pub(super) fn store(storage: &Arc<dyn Storage>, table: &str, key: Uuid, bits: Option<i64>) {
    storage.row_store().insert(table, row(key, bits)).expect("store a row");
}

// MARK: - Receiving

/// The next change, within [`WAIT`].
pub(super) fn next(output: &Receiver<TableChange>, label: &str) -> TableChange {
    output.recv_timeout(WAIT).unwrap_or_else(|error| panic!("{label}: expected a change, got {error:?}"))
}

/// Every change until the output finishes; a still-open output is a failure.
pub(super) fn drain(output: &Receiver<TableChange>, label: &str) -> Vec<TableChange> {
    let mut received = Vec::new();
    loop {
        match output.recv_timeout(WAIT) {
            Ok(change) => received.push(change),
            Err(RecvTimeoutError::Disconnected) => return received,
            Err(RecvTimeoutError::Timeout) => panic!("{label}: the output did not finish after its upstream ended"),
        }
    }
}

/// Nothing arrives within [`QUIET`] and the output is still open.
pub(super) fn quiet(output: &Receiver<TableChange>, label: &str) {
    match output.recv_timeout(QUIET) {
        Err(RecvTimeoutError::Timeout) => {}
        other => panic!("{label}: expected nothing on a live output, got {other:?}"),
    }
}

/// The synthetic tombstone's shape (C1.1).
pub(super) fn assert_tombstone(change: &TableChange, table: &str, key: Uuid, label: &str) {
    assert_eq!(change.table, table, "{label}: the tombstone names the table");
    assert_eq!(change.event, StorageEvent::Delete, "{label}: the tombstone is a delete");
    assert_eq!(change.row_key, Some(key), "{label}: the tombstone names the row key");
    assert_eq!(change.values, None, "{label}: the tombstone carries no values");
    assert_eq!(change.hlc, None, "{label}: the tombstone carries no HLC");
    assert_eq!(change.origin, ChangeOrigin::Local, "{label}: the tombstone is local");
    assert_eq!(change.changed_columns, None, "{label}: the tombstone names no columns");
}

/// The change arrived unchanged.
pub(super) fn assert_unchanged(got: &TableChange, sent: &TableChange, label: &str) {
    assert_eq!(got.table, sent.table, "{label}: table unchanged");
    assert_eq!(got.event, sent.event, "{label}: event unchanged");
    assert_eq!(got.row_key, sent.row_key, "{label}: row key unchanged");
    assert_eq!(got.values, sent.values, "{label}: values unchanged");
    assert_eq!(got.hlc, sent.hlc, "{label}: HLC unchanged");
    assert_eq!(got.origin, sent.origin, "{label}: origin unchanged");
    assert_eq!(got.changed_columns, sent.changed_columns, "{label}: changed columns unchanged");
}

/// A SQLite estate with the six tables, in a scratch directory that drops after
/// the store closes (fields drop in declaration order).
pub(super) struct Probe { pub(super) base: Arc<dyn Storage>, _scratch: ScratchDir }

pub(super) fn sqlite_probe(tables: Vec<TableDeclaration>) -> Probe {
    let scratch = ScratchDir::new("outbound");
    let config = EstateConfiguration::new(Uuid::new_v4(),
        BackendConfiguration::Sqlite { path: scratch.file("outbound.sqlite"), busy_timeout_secs: 5.0 });
    let base: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).expect("create"));
    base.open(&SchemaDeclaration::new("SensitivityOutboundProbe", 1, tables)).expect("schema");
    Probe { base, _scratch: scratch }
}
