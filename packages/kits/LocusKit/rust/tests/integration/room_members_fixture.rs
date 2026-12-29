// codechi:test integration
use std::collections::BTreeMap;
use std::sync::{atomic::{AtomicBool, Ordering}, Arc, Mutex};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::{schema::SchemaDeclaration, sqlite::SqliteStorage, *};
use crate::scratch::ScratchDir;
use uuid::Uuid;

const NOW: i64 = 1_700_000_001_000;
pub(crate) type ReadRecord = (String, Vec<String>, Vec<String>, usize);

struct RecordingStorage {
    base: Arc<dyn Storage>,
    reads: Arc<Mutex<Vec<ReadRecord>>>,
    groups: Arc<Mutex<Vec<String>>>,
    active: Arc<AtomicBool>,
}
struct RecordingRows {
    base: Arc<dyn RowStore>,
    reads: Arc<Mutex<Vec<ReadRecord>>>,
    groups: Arc<Mutex<Vec<String>>>,
    active: Arc<AtomicBool>,
}
impl RecordingRows {
    fn record(&self, t: &str, c: &[&str], o: &[OrderClause], skipped: usize) {
        if self.active.load(Ordering::SeqCst) {
            self.reads.lock().unwrap().push((t.into(), c.iter().map(|v| v.to_string()).collect(),
                o.iter().map(|v| v.column.name.clone()).collect(), skipped));
            assert!(t != "drawers" || !c.is_empty(), "unprojected drawers read");
        }
    }
}
impl RowStore for RecordingRows {
    fn insert(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { self.base.insert(t, v) }
    fn upsert(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> { self.base.upsert(t, v, c) }
    fn update(&self, t: &str, v: BTreeMap<String, TypedValue>, p: &StoragePredicate) -> StorageResult<usize> { self.base.update(t, v, p) }
    fn delete(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> { self.base.delete(t, p) }
    fn count(&self, t: &str, p: Option<&StoragePredicate>) -> StorageResult<usize> { self.base.count(t, p) }
    fn count_grouped(&self, t: &str, g: &GroupKey, p: Option<&StoragePredicate>) -> StorageResult<Vec<RowGroupCount>> {
        if self.active.load(Ordering::SeqCst) { self.groups.lock().unwrap().push(t.into()); }
        self.base.count_grouped(t, g, p)
    }
    fn query(&self, t: &str, p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        self.record(t, &[], o, 0); self.base.query(t, p, o, l, f)
    }
    fn query_skip_corrupt(&self, t: &str, p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> {
        self.record(t, &[], o, 0); self.base.query_skip_corrupt(t, p, o, l, f)
    }
    fn query_projected(&self, t: &str, c: &[&str], p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>) -> StorageResult<Vec<StorageRow>> {
        self.record(t, c, o, 0); self.base.query_projected(t, c, p, o, l, f)
    }
    fn query_projected_skip_corrupt(&self, t: &str, c: &[&str], p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>) -> StorageResult<(Vec<StorageRow>, usize)> {
        let (mut rows, skipped) = self.base.query_projected_skip_corrupt(t, c, p, o, l, f)?;
        let count = rows.len();
        rows.retain(|r| t != "drawers" || !matches!(r.get("adjectiveBitmap"), Some(TypedValue::Text(s)) if s == "invalid-bitmap"));
        let total = skipped + (count - rows.len());
        self.record(t, c, o, total);
        Ok((rows, total))
    }
}
impl Storage for RecordingStorage {
    fn configuration(&self) -> &EstateConfiguration { self.base.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> { Arc::new(RecordingRows { base: self.base.row_store(), reads: self.reads.clone(), groups: self.groups.clone(), active: self.active.clone() }) }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.base.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.base.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.base.observer() }
    fn open(&self, s: &SchemaDeclaration) -> StorageResult<()> { self.base.open(s) }
    fn close(&self) -> StorageResult<()> { self.base.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.base.current_schema_version() }
    fn current_schema_version_for(&self, k: &str) -> StorageResult<i32> { self.base.current_schema_version_for(k) }
    fn table_exists(&self, n: &str) -> StorageResult<bool> { self.base.table_exists(n) }
    fn has_no_tables(&self) -> StorageResult<bool> { self.base.has_no_tables() }
    fn rename_schema_kit(&self, a: &str, b: &str) -> StorageResult<SchemaKitRenameOutcome> { self.base.rename_schema_kit(a, b) }
    fn migrate(&self, s: &SchemaDeclaration) -> StorageResult<()> { self.base.migrate(s) }
    fn transaction(&self, i: IsolationLevel, f: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>) -> StorageResult<()> { self.base.transaction(i, f) }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.base.open_existing_for_upgrade(schema) }
    fn database_has_user_tables(&self) -> StorageResult<bool> { self.base.database_has_user_tables() }
}

pub(crate) struct Fixture {
    pub estate: Estate,
    pub rows: Arc<dyn RowStore>,
    pub room: String,
    pub chest: String,
    pub empty: String,
    pub reads: Arc<Mutex<Vec<ReadRecord>>>,
    pub groups: Arc<Mutex<Vec<String>>>,
    _scratch: ScratchDir,
}
impl Fixture {
    pub fn new() -> Self {
        let scratch = ScratchDir::new("room-members");
        let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
            path: scratch.file("estate.sqlite"), busy_timeout_secs: 5.0,
        });
        let base: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).unwrap());
        let reads = Arc::new(Mutex::new(Vec::new()));
        let groups = Arc::new(Mutex::new(Vec::new()));
        let active = Arc::new(AtomicBool::new(false));
        let storage: Arc<dyn Storage> = Arc::new(RecordingStorage { base: base.clone(), reads: reads.clone(), groups: groups.clone(), active: active.clone() });
        let store = Arc::new(InMemoryDrawerStore::with_dyn_storage(storage, NOW, None).unwrap());
        let estate = Estate::create(store, OwnerCredentials::new("owner"), None).unwrap();
        let mut frame = CaptureFrame::new("seed".repeat(16384), CaptureChannel::Typed, "study", LatticeAnchor::udc("5"), "test", "v1");
        frame.wing = Some("w".into());
        let room = estate.capture(frame, NOW).unwrap().parent_node_id;
        estate.rebin_room("w", "study", NOW + 1).unwrap();
        let chest = estate.chests_in("w", "study").unwrap()[0].chest_node_id.clone();
        let mut empty = CaptureFrame::new("empty seed", CaptureChannel::Typed, "empty", LatticeAnchor::udc("5"), "test", "v1");
        empty.wing = Some("w".into());
        let empty = estate.capture(empty, NOW + 2).unwrap().parent_node_id;
        let rows = base.row_store();
        let template = rows.query("drawers", None, &[], None, None).unwrap().into_iter()
            .find(|r| r.get("content") == Some(&TypedValue::Text("seed".repeat(16384)))).unwrap().values;
        rows.delete("drawers", &StoragePredicate::IsTrue).unwrap();
        for (id, parent, bits, time, tombstone) in [
            ("00000000-0000-0000-0000-00000000000A", room.to_uppercase(), 0, 4, false),
            ("00000000-0000-0000-0000-00000000000a", room.to_lowercase(), (3 << 12) + 1025, 3, false),
            ("00000000-0000-0000-0000-00000000000b", chest.to_uppercase(), 1048576 + (3 << 12) + 49 * 64 + 33, 2, false),
            ("00000000-0000-0000-0000-00000000000C", chest.to_lowercase(), 1922, 1, false),
            ("00000000-0000-0000-0000-00000000000d", chest.to_lowercase(), 0, 0, true),
            ("00000000-0000-0000-0000-00000000000e", empty.to_uppercase(), 0, 0, true),
            ("00000000-0000-0000-0000-00000000000f", "Odd-Key".into(), 0, 5, false),
            ("00000000-0000-0000-0000-000000000010", "odd-key".into(), 0, 6, false),
            ("00000000-0000-0000-0000-000000000011", "AbCdEf01-2345-6789-aBcD-eF0123456789".into(), 0, 7, false),
        ] {
            let mut values = template.clone();
            values.retain(|key, _| !key.starts_with("g_"));
            values.insert("id".into(), TypedValue::Text(id.into()));
            values.insert("parent_node_id".into(), TypedValue::Text(parent));
            values.insert("adjectiveBitmap".into(), TypedValue::Bitmap(bits));
            values.insert("eventTime".into(), TypedValue::Timestamp(NOW + time));
            values.insert("tombstonedAt".into(), if tombstone { TypedValue::Timestamp(NOW + 10) } else { TypedValue::Null });
            rows.insert("drawers", values).unwrap();
        }
        active.store(true, Ordering::SeqCst);
        Fixture { estate, rows, room: room.to_uppercase(), chest: chest.to_uppercase(), empty: empty.to_uppercase(), reads, groups, _scratch: scratch }
    }

    pub fn empty_estate() -> (Estate, ScratchDir) {
        let scratch = ScratchDir::new("empty-container-counts");
        let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite {
            path: scratch.file("estate.sqlite"), busy_timeout_secs: 5.0,
        });
        let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).unwrap());
        let store = Arc::new(InMemoryDrawerStore::with_dyn_storage(storage, NOW, None).unwrap());
        (Estate::create(store, OwnerCredentials::new("owner"), None).unwrap(), scratch)
    }
}
