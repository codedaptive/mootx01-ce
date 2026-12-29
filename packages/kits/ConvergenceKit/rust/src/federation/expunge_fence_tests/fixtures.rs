//! Fixtures the expunge fence groups share: the estates, manifests, queued entries and side-table reads.
//! Over 150 lines: it is the expunge fence groups' shared fixtures, kept whole under 300 so each group file stays tests only.

use super::relay::RecordingRelay;
use super::*;

const KIT: &str = "expunge-fence-kit";
pub(super) const FENCE: &str = "_fed_outbound_fence";
/// Timeout for explicit barrier and polling waits; thread joins are not timed.
pub(super) const WAIT: Duration = Duration::from_secs(10);
pub(super) const LWW: ConflictPolicy = ConflictPolicy::LastWriterWinsByHLC;

// ----- fixtures ----------------------------------------------------------------

fn items_table(name: &str) -> TableDeclaration {
    TableDeclaration::new(
        name,
        vec![
            ColumnDeclaration::new("id", ColumnType::Uuid),
            ColumnDeclaration::new("note", ColumnType::Text),
        ],
        vec!["id".to_string()],
    )
}

pub(super) fn fixture_schema() -> SchemaDeclaration {
    SchemaDeclaration::new(KIT, 1, vec![items_table("items"), items_table("other")])
}

/// An InMemory estate with the `items` and `other` tables and the Federation side schema.
pub(super) fn make_storage() -> Arc<dyn Storage> {
    let storage: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    storage.open(&fixture_schema()).expect("open the fixture schema");
    ensure_fed_sync_meta_table(&*storage).expect("ensure the federation side schema");
    storage
}

pub(super) fn identity() -> Arc<LocalIdentity> {
    Arc::new(LocalIdentity::generate())
}

/// A manifest over `tables`, with an optional outbound authorizer.
pub(super) fn manifest(
    tables: &[&str],
    policy: ConflictPolicy,
    authorizer: Option<Arc<dyn OutboundSyncAuthorizing>>,
) -> SyncManifest {
    let synced: Vec<SyncedTable> = tables
        .iter()
        .map(|name| {
            SyncedTable::new(*name, "id")
                .with_direction(SyncDirection::Bidirectional)
                .with_conflict_policy(policy)
        })
        .collect();
    let mut built = SyncManifest::new(KIT, 1, "zone-test", synced);
    built.outbound_authorizer = authorizer;
    built
}

pub(super) fn new_engine(identity: &Arc<LocalIdentity>, relay: &Arc<RecordingRelay>) -> FederationSyncEngine {
    FederationSyncEngine::new(identity.clone(), relay.clone())
}

/// The record a queued outbox entry holds: one `items` insert with the given note.
pub(super) fn queued_record(table: &str, key: Uuid, time: i64, note: &str) -> SyncRecord {
    let values = BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(key)),
        ("note".to_string(), TypedValue::Text(note.to_string())),
    ]);
    let hlc = HLC { physical_time: time, logical_count: 0, node_id: 1 };
    SyncRecord::new(table, SyncEventKind::Update, key, Some(SyncValueMap::from_typed(values)), hlc, 1, KIT)
}

/// Writes one queued `_fed_outbox` row for `record`, its row key spelled as `spelling`,
/// the way a durable entry is stored. Returns the payload bytes.
pub(super) fn plant(storage: &dyn Storage, record: SyncRecord, spelling: &str) -> Vec<u8> {
    let payload = serde_json::to_vec(&record).expect("encode the record");
    let values = BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(Uuid::new_v4())),
        ("table_name".to_string(), TypedValue::Text(record.table.clone())),
        ("row_key".to_string(), TypedValue::Text(spelling.to_string())),
        ("hlc_wire".to_string(), TypedValue::Blob(HLC::from(record.hlc).wire_bytes().to_vec())),
        ("payload".to_string(), TypedValue::Blob(payload.clone())),
        ("enqueued_at".to_string(), TypedValue::Text("2026-11-02T00:00:00Z".to_string())),
    ]);
    storage.row_store().insert(FED_OUTBOX_TABLE, values).expect("plant the queued entry");
    payload
}

pub(super) fn write_item(storage: &dyn Storage, id: Uuid, note: &str) {
    let values = BTreeMap::from([
        ("id".to_string(), TypedValue::Uuid(id)),
        ("note".to_string(), TypedValue::Text(note.to_string())),
    ]);
    storage.row_store().upsert("items", values, &["id".to_string()]).expect("upsert the item row");
}

/// The note of the `items` row `id`, or None when there is no row.
pub(super) fn item_note(storage: &dyn Storage, id: Uuid) -> Option<String> {
    let predicate = StoragePredicate::Eq(
        Column::new("items".to_string(), "id".to_string()),
        TypedValue::Uuid(id),
    );
    let rows = storage.row_store().query("items", Some(&predicate), &[], None, None).expect("query the item row");
    let note = rows.first().and_then(|row| match row.get("note") {
        Some(TypedValue::Text(note)) => Some(note.clone()),
        _ => None,
    });
    note
}

/// The (table name, row key) of every row in `side_table`. A row key that is not a UUID is skipped.
pub(super) fn side_keys(storage: &dyn Storage, side_table: &str) -> BTreeSet<(String, Uuid)> {
    let rows = storage.row_store().query(side_table, None, &[], None, None).expect("query the side table");
    let keys: BTreeSet<(String, Uuid)> = rows
        .iter()
        .filter_map(|row| match (row.get("table_name"), row.get("row_key")) {
            (Some(TypedValue::Text(table)), Some(TypedValue::Text(key))) => {
                Uuid::parse_str(key).ok().map(|id| (table.clone(), id))
            }
            _ => None,
        })
        .collect();
    keys
}

/// The (table, key) pairs for `keys` of `table`.
pub(super) fn pairs(table: &str, keys: &[Uuid]) -> BTreeSet<(String, Uuid)> {
    keys.iter().map(|key| (table.to_string(), *key)).collect()
}

/// The number of rows in `table` whose `primary_key` is `key`.
pub(super) fn side_rows_for(storage: &dyn Storage, table: &str, key: Uuid) -> usize {
    let rows = storage.row_store().query(table, None, &[], None, None).expect("query the side table");
    let count = rows
        .iter()
        .filter(|row| {
            matches!(row.get("primary_key"), Some(TypedValue::Text(text)) if Uuid::parse_str(text).ok() == Some(key))
        })
        .count();
    count
}

/// The payload of every queued `_fed_outbox` entry.
pub(super) fn outbox_payloads(storage: &dyn Storage) -> Vec<Vec<u8>> {
    let rows = storage.row_store().query(FED_OUTBOX_TABLE, None, &[], None, None).expect("query the outbox");
    let payloads: Vec<Vec<u8>> = rows
        .iter()
        .filter_map(|row| match row.get("payload") {
            Some(TypedValue::Blob(bytes)) => Some(bytes.clone()),
            _ => None,
        })
        .collect();
    payloads
}

/// Fences `keys` of `table` in one serializable transaction. Returns the newly fenced count.
pub(super) fn fence(storage: &dyn Storage, table: &str, keys: &[Uuid]) -> StorageResult<usize> {
    let mut fenced = 0;
    storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        fenced = fed_outbound_fence_entries(txn, table, keys)?;
        Ok(())
    })?;
    Ok(fenced)
}

/// The erasure: fences `keys` and drops their queued entries in one serializable
/// transaction. Returns (newly fenced, dropped).
pub(super) fn expunge(storage: &dyn Storage, table: &str, keys: &[Uuid]) -> StorageResult<(usize, usize)> {
    let mut counts = (0, 0);
    storage.transaction(IsolationLevel::Serializable, &mut |txn| {
        let fenced = fed_outbound_fence_entries(txn, table, keys)?;
        let dropped = fed_outbox_delete_entries(txn, table, keys)?;
        counts = (fenced, dropped);
        Ok(())
    })?;
    Ok(counts)
}

/// Whether an envelope's signature verifies over its own signing bytes.
pub(super) fn envelope_verifies(envelope: &SignedEnvelope) -> bool {
    let signed = envelope_signing_bytes(
        &envelope.sender_public_key,
        PayloadKind::SyncRecordBatch,
        &envelope.payload,
        &envelope.hlc,
    );
    verify_signature(&envelope.signature, &signed, &envelope.sender_public_key)
}

/// Runs one push on its own thread and returns the engine with the push's result.
pub(super) fn push_on_thread(mut engine: FederationSyncEngine) -> (FederationSyncEngine, SyncResult<SyncReceipt>) {
    let receipt = engine.push();
    (engine, receipt)
}

// ----- SQLite estate -----------------------------------------------------------

/// A scratch directory holding one SQLite estate file. It is removed when the test ends.
pub(super) struct Scratch(pub(super) PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Opens the SQLite estate at `path` with the fixture schema and the Federation side schema.
pub(super) fn open_sqlite(path: &str, estate_id: Uuid) -> Arc<dyn Storage> {
    let backend = BackendConfiguration::Sqlite { path: path.to_string(), busy_timeout_secs: 5.0 };
    let storage: Arc<dyn Storage> = Arc::new(
        SqliteStorage::new(EstateConfiguration::new(estate_id, backend)).expect("open the SQLite estate"),
    );
    storage.open(&fixture_schema()).expect("open the fixture schema");
    ensure_fed_sync_meta_table(&*storage).expect("ensure the federation side schema");
    storage
}
