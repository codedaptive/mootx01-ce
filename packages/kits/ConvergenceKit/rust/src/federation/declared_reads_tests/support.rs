//! The probe storage, fixtures and paired engines the declared-reads groups share.
//! Over 150 lines: it is the declared-reads groups' shared setup (the probe double, record fixtures and paired engines), kept whole under 300 so each group file stays tests only.

use super::*;

const KIT: &str = "declared-reads-kit";

/// A row operation as the probe records it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Op { Insert, Upsert, Update, Delete, InsertSync, UpsertSync, DeleteSync, Query, Count }

/// What the probe refuses, and every row operation it saw, on the storage,
/// its row stores and its transactions alike. `constraint` picks a
/// `ConstraintViolation` refusal instead of `InvalidQuery`: a side-table
/// read refused that way must still be `Failed`, never `Refused`.
#[derive(Default)]
pub(super) struct Probe {
    pub(super) refuse: Vec<(&'static str, Op)>,
    pub(super) refuse_open: bool,
    pub(super) constraint: bool,
    pub(super) seen: Mutex<Vec<(String, Op)>>,
}

impl Probe {
    fn hit(&self, table: &str, op: Op) -> StorageResult<()> {
        self.seen.lock().expect("probe log").push((table.to_string(), op));
        if self.refuse.iter().any(|(t, o)| *t == table && *o == op) { Err(self.refusal(table)) } else { Ok(()) }
    }
    fn refusal(&self, table: &str) -> StorageError {
        let detail = format!("table {table} is not declared on this storage");
        if self.constraint { StorageError::ConstraintViolation { detail } } else { StorageError::InvalidQuery { detail } }
    }
    /// Every operation the probe saw on `table`, in order.
    pub(super) fn touched(&self, table: &str) -> Vec<Op> {
        self.touched_after(table, 0)
    }
    /// The operations on `table` the probe saw after its first `mark` operations.
    pub(super) fn touched_after(&self, table: &str, mark: usize) -> Vec<Op> {
        self.seen.lock().expect("probe log").iter().skip(mark).filter(|(t, _)| t == table).map(|(_, op)| *op).collect()
    }
    /// How many operations the probe has seen, on every table.
    pub(super) fn seen_count(&self) -> usize {
        self.seen.lock().expect("probe log").len()
    }
}

struct ProbeStorage { inner: Arc<dyn Storage>, probe: Arc<Probe> }
struct ProbeRows { inner: Arc<dyn RowStore>, probe: Arc<Probe> }
struct ProbeTransaction<'a> { inner: &'a dyn StorageTransaction, probe: Arc<Probe> }

impl RowStore for ProbeRows {
    fn insert(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.probe.hit(t, Op::Insert)?; self.inner.insert(t, v)
    }
    fn upsert(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> {
        self.probe.hit(t, Op::Upsert)?; self.inner.upsert(t, v, c)
    }
    fn update(&self, t: &str, v: BTreeMap<String, TypedValue>, p: &StoragePredicate) -> StorageResult<usize> {
        self.probe.hit(t, Op::Update)?; self.inner.update(t, v, p)
    }
    fn delete(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> {
        self.probe.hit(t, Op::Delete)?; self.inner.delete(t, p)
    }
    fn insert_sync(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> {
        self.probe.hit(t, Op::InsertSync)?; self.inner.insert_sync(t, v)
    }
    fn upsert_sync(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> {
        self.probe.hit(t, Op::UpsertSync)?; self.inner.upsert_sync(t, v, c)
    }
    fn delete_sync(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> {
        self.probe.hit(t, Op::DeleteSync)?; self.inner.delete_sync(t, p)
    }
    fn query(&self, t: &str, p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>)
        -> StorageResult<Vec<StorageRow>> { self.probe.hit(t, Op::Query)?; self.inner.query(t, p, o, l, f) }
    fn count(&self, t: &str, p: Option<&StoragePredicate>) -> StorageResult<usize> {
        self.probe.hit(t, Op::Count)?; self.inner.count(t, p)
    }
}

impl StorageTransaction for ProbeTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(ProbeRows { inner: self.inner.row_store(), probe: self.probe.clone() })
    }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> { self.inner.audit_log() }
}

impl Storage for ProbeStorage {
    fn configuration(&self) -> &persistence_kit::EstateConfiguration { self.inner.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(ProbeRows { inner: self.inner.row_store(), probe: self.probe.clone() })
    }
    fn blob_store(&self) -> Arc<dyn persistence_kit::BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn persistence_kit::AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn persistence_kit::StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        if self.probe.refuse_open { return Err(self.probe.refusal(&schema.kit_id)); }
        self.inner.open(schema)
    }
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
        let probe = self.probe.clone();
        self.inner.transaction(isolation, &mut |txn| block(&ProbeTransaction { inner: txn, probe: probe.clone() }))
    }
}

/// An in-memory storage with `items` (id, note) open and, when `ensured`,
/// the federation side tables opened.
pub(super) fn raw_storage(ensured: bool) -> Arc<dyn Storage> {
    let s = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    s.open(&SchemaDeclaration::new(KIT, 1, vec![TableDeclaration::new("items",
        vec![ColumnDeclaration::new("id", ColumnType::Uuid), ColumnDeclaration::new("note", ColumnType::Text)],
        vec!["id".to_string()])])).expect("open items schema");
    if ensured { ensure_fed_sync_meta_table(&*s).expect("ensure_fed_sync_meta_table"); }
    s
}

pub(super) fn probed(raw: &Arc<dyn Storage>, probe: Probe) -> (Arc<dyn Storage>, Arc<Probe>) {
    let probe = Arc::new(probe);
    (Arc::new(ProbeStorage { inner: raw.clone(), probe: probe.clone() }), probe)
}

fn table(policy: ConflictPolicy) -> SyncedTable {
    SyncedTable::new("items", "id").with_direction(SyncDirection::Bidirectional).with_conflict_policy(policy)
}

pub(super) fn manifest(policy: ConflictPolicy) -> SyncManifest {
    manifest_at(policy, 1)
}

pub(super) fn manifest_at(policy: ConflictPolicy, version: i32) -> SyncManifest {
    SyncManifest::new(KIT, version, "zone", vec![table(policy)])
}

pub(super) fn upsert(table_name: &str, row_id: Uuid, note: &str, at: i64) -> SyncRecord {
    upsert_at(table_name, row_id, note, at, 1)
}

pub(super) fn upsert_at(table_name: &str, row_id: Uuid, note: &str, at: i64, version: i32) -> SyncRecord {
    let values = BTreeMap::from([("id".to_string(), TypedValue::Uuid(row_id)),
        ("note".to_string(), TypedValue::Text(note.into()))]);
    SyncRecord::new(table_name, SyncEventKind::Update, row_id, Some(SyncValueMap::from_typed(values)),
        HLC { physical_time: at, logical_count: 0, node_id: 1 }, version, KIT)
}

pub(super) fn tombstone_at(row_id: Uuid, at: i64, version: i32) -> SyncRecord {
    SyncRecord::new_tombstone("items", row_id, HLC { physical_time: at, logical_count: 0, node_id: 1 }, version, KIT)
}

/// The number of records held in `_fed_pending_skew`, read on the raw storage.
pub(super) fn held(raw: &Arc<dyn Storage>) -> usize {
    raw.row_store().count(FED_PENDING_SKEW_TABLE, None).expect("count _fed_pending_skew")
}

/// A sender and a receiver paired over one relay, both enabled at schema
/// version 1 under one policy. The receiver runs on `raw` itself, so a
/// test can re-enable it later behind a probe over the same storage; each
/// side persists the pairing while enabled, and the receiver's `_fed_peers`
/// row reloads on that enable.
pub(super) struct Paired { pub(super) sender: FederationSyncEngine, pub(super) receiver: FederationSyncEngine, pub(super) raw: Arc<dyn Storage> }

pub(super) fn paired(policy: ConflictPolicy) -> Paired {
    let relay = Arc::new(FederationRelay::new());
    let mut sender = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay.clone());
    let mut receiver = FederationSyncEngine::new(Arc::new(LocalIdentity::generate()), relay);
    let raw = raw_storage(false);
    sender.enable(manifest(policy), raw_storage(false)).expect("enable sender");
    receiver.enable(manifest(policy), raw.clone()).expect("enable receiver");
    let family = crate::pairing::HyperplaneFamilySpec::new(42);
    sender.pair(&receiver, family.clone()).expect("pair sender");
    receiver.pair(&sender, family).expect("pair receiver");
    Paired { sender, receiver, raw }
}

impl Paired {
    /// Send `record` through the sender's outbox and relay, then pull it.
    pub(super) fn deliver(&mut self, record: SyncRecord) -> SyncReceipt {
        self.sender.enqueue(record).expect("enqueue");
        self.sender.push().expect("push");
        self.receiver.pull().expect("pull")
    }

    /// Hold `held_record` (schema version 2) at the receiver, which runs at
    /// version 1, then disable the receiver and enable it at version 2
    /// behind `storage`. That enable replays the held record through it.
    pub(super) fn hold_then_replay(&mut self, held_record: SyncRecord, policy: ConflictPolicy, storage: Arc<dyn Storage>) {
        let holding = self.deliver(held_record);
        assert_eq!((holding.conflicts, holding.pulled), (0, 0), "the newer-schema record is held, not applied");
        assert_eq!(held(&self.raw), 1, "the record is held in _fed_pending_skew");
        self.receiver.disable().expect("disable receiver");
        self.receiver.enable(manifest_at(policy, 2), storage).expect("re-enable: a failed replay is not a failed enable");
    }
}

/// What a failed `enable` must leave: not enabled, and no manifest,
/// storage, relay inbox or observer worker.
pub(super) fn assert_nothing_left(engine: &FederationSyncEngine, label: &str) {
    assert!(!engine.state.enabled, "{label}: not enabled");
    assert!(engine.state.manifest.is_none(), "{label}: no manifest is kept");
    assert!(engine.state.storage.is_none(), "{label}: no storage is kept");
    assert!(engine.state.inbox.is_none(), "{label}: no relay inbox is kept");
    assert!(engine.state.observer_workers.is_empty(), "{label}: no observer worker is running");
}

/// The row's `note`, or `None` when the row is absent.
pub(super) fn note_of(raw: &Arc<dyn Storage>, row_id: Uuid) -> Option<String> {
    let pred = StoragePredicate::Eq(Column::new("items".to_string(), "id".to_string()), TypedValue::Uuid(row_id));
    let rows = raw.row_store().query("items", Some(&pred), &[], None, None).expect("query items");
    match rows.into_iter().next()?.get("note")? {
        TypedValue::Text(s) => Some(s.clone()),
        _ => None,
    }
}
