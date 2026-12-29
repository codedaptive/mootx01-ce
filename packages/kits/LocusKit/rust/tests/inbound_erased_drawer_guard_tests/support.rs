//! Shared setup for the `inbound_erased_drawer_guard_tests` tests.
//!
//! One support file per test folder holds every helper two or more of its test files use,
//! so this file runs past 150 lines.

use std::collections::BTreeMap;
use std::sync::Arc;

use locus_kit::adjectives::{AdjectiveSensitivity, State};
use locus_kit::drawer::Drawer;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::inbound_sync::{InboundSyncStorage, ERASED_DRAWER_WRITE_REFUSAL};
use locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage;
use persistence_kit::*;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::schema::{ColumnDeclaration, SchemaDeclaration, TableDeclaration};
use uuid::Uuid;

use crate::scratch::ScratchDir;

pub(super) const NOW: i64 = 1_790_000_000;
/// Lowercase, as the Rust port writes ids. The other port writes ids uppercase, so
/// both cases are exercised: the uppercase spelling is a different string, and id
/// matching must cover both.
pub(super) const ID: &str = "e7e7e7e7-a1b2-4c3d-8e4f-e7e7e7e7e7e7";
pub(super) const CONTENT: &str = "a private note the owner later erased";
pub(super) const LEDGER: &str = "erasure_ledger";

// Estates

/// The backends the guard is proved on with the full LocusKit schema.
#[derive(Debug, Clone, Copy)]
pub(super) enum Backend { InMemory, Sqlite }

/// A LocusKit estate: its store (the erase path), its raw storage (the
/// observer), and the scratch directory holding its SQLite file (`None` on
/// InMemory). Fields drop in declaration order, so the store and storage close
/// before the directory is deleted.
pub(super) struct Estate { pub(super) store: Box<dyn DrawerStore>, pub(super) raw: Arc<dyn Storage>, pub(super) _scratch: Option<ScratchDir> }

pub(super) fn estate(backend: Backend) -> Estate {
    let (store, scratch): (Box<dyn DrawerStore>, Option<ScratchDir>) = match backend {
        Backend::InMemory => (Box::new(InMemoryDrawerStore::new(NOW, None).unwrap()), None),
        Backend::Sqlite => {
            let scratch = ScratchDir::new("r7");
            let path = scratch.file("locus_r7.sqlite");
            (Box::new(SqliteDrawerStore::from_path(&path, NOW, None, 5.0).unwrap()), Some(scratch))
        }
    };
    let raw = store.storage().expect("the store exposes its storage");
    Estate { store, raw, _scratch: scratch }
}

/// File the drawer under `id`, with content and no accepted state (an
/// ever-accepted drawer cannot be expunged, S-3).
pub(super) fn file(e: &Estate, id: &str) {
    let mut drawer = Drawer::new(id, CONTENT, &Uuid::new_v4().to_string(), "test", NOW, "test-v1");
    drawer.udc_code = "001".to_string();
    e.store.add_drawer(&drawer, NOW).unwrap();
}

pub(super) fn spellings(id: &str) -> Vec<TypedValue> {
    locus_kit::id_binding::text_id_spellings(id).into_iter().map(TypedValue::Text).collect()
}

/// Every drawers row with `id` in any spelling, as stored.
pub(super) fn drawer_rows(raw: &dyn Storage, id: &str) -> Vec<BTreeMap<String, TypedValue>> {
    raw.row_store().query("drawers", Some(&StoragePredicate::In(Column::new("drawers", "id"), spellings(id))), &[], None, None)
        .unwrap().into_iter().map(|row| row.values).collect()
}

/// Every ledger row, as stored.
pub(super) fn ledger(raw: &dyn Storage) -> Vec<BTreeMap<String, TypedValue>> {
    raw.row_store().query(LEDGER, None, &[], None, None).unwrap().into_iter().map(|row| row.values).collect()
}

/// The drawer row a peer sends: the stored row less its generated columns.
pub(super) fn sent_row(raw: &dyn Storage, id: &str) -> BTreeMap<String, TypedValue> {
    let mut rows = drawer_rows(raw, id);
    assert_eq!(rows.len(), 1, "one stored row");
    rows.remove(0).into_iter().filter(|(k, _)| !k.starts_with("g_")).collect()
}

pub(super) fn tombstoned(row: &BTreeMap<String, TypedValue>) -> bool {
    let state = match row.get("adjectiveBitmap") { Some(TypedValue::Bitmap(b)) | Some(TypedValue::Int(b)) => *b & 63, _ => -1 };
    state == State::Tombstoned.raw_value() || row.get("tombstonedAt").is_some_and(|t| !matches!(t, TypedValue::Null))
}

// The write paths

/// The sync-tagged write paths an engine reaches the seam by.
#[derive(Debug, Clone, Copy)]
pub(super) enum Path {
    Upsert, Insert, UpsertInTransaction, InsertInTransaction, UpsertThroughCeiling, InsertThroughCeiling,
    UpsertThroughCeilingInTransaction, InsertThroughCeilingInTransaction,
}

pub(super) const PATHS: [Path; 6] = [Path::Upsert, Path::Insert, Path::UpsertInTransaction, Path::InsertInTransaction,
    Path::UpsertThroughCeiling, Path::InsertThroughCeiling];

/// The write routes the ledger-presence gates (G1-G4) run: the seam and the
/// ceiling, each directly and inside a caller's block, as the Swift gates'
/// `Entry` cases do.
pub(super) const PROBE_PATHS: [Path; 8] = [Path::Upsert, Path::Insert, Path::UpsertInTransaction, Path::InsertInTransaction,
    Path::UpsertThroughCeiling, Path::InsertThroughCeiling,
    Path::UpsertThroughCeilingInTransaction, Path::InsertThroughCeilingInTransaction];

/// Send `row` to `table` through `path`, over `raw`.
pub(super) fn send(raw: &Arc<dyn Storage>, path: Path, table: &str, row: BTreeMap<String, TypedValue>) -> StorageResult<()> {
    let key = ["id".to_string()];
    let seam = InboundSyncStorage::new(raw.clone(), crate::support::fixed_clock::fixed_clock());
    match path {
        Path::Upsert => seam.row_store().upsert_sync(table, row, &key).map(|_| ()),
        Path::Insert => seam.row_store().insert_sync(table, row).map(|_| ()),
        Path::UpsertInTransaction | Path::InsertInTransaction => {
            let mut written = Ok(());
            let outer = seam.transaction(IsolationLevel::Serializable, &mut |txn| {
                written = match path {
                    Path::UpsertInTransaction => txn.row_store().upsert_sync(table, row.clone(), &key).map(|_| ()),
                    _ => txn.row_store().insert_sync(table, row.clone()).map(|_| ()),
                };
                written.clone()
            });
            outer.and(written)
        }
        Path::UpsertThroughCeiling | Path::InsertThroughCeiling => {
            let ceiling = SensitivityFilteredStorage::new(raw.clone(), AdjectiveSensitivity::Elevated, crate::support::fixed_clock::fixed_clock());
            match path {
                Path::UpsertThroughCeiling => ceiling.row_store().upsert_sync(table, row, &key).map(|_| ()),
                _ => ceiling.row_store().insert_sync(table, row).map(|_| ()),
            }
        }
        Path::UpsertThroughCeilingInTransaction | Path::InsertThroughCeilingInTransaction => {
            let ceiling = SensitivityFilteredStorage::new(raw.clone(), AdjectiveSensitivity::Elevated, crate::support::fixed_clock::fixed_clock());
            let mut written = Ok(());
            let outer = ceiling.transaction(IsolationLevel::Serializable, &mut |txn| {
                written = match path {
                    Path::UpsertThroughCeilingInTransaction => txn.row_store().upsert_sync(table, row.clone(), &key).map(|_| ()),
                    _ => txn.row_store().insert_sync(table, row.clone()).map(|_| ()),
                };
                written.clone()
            });
            outer.and(written)
        }
    }
}

pub(super) fn assert_refused(label: &str, result: StorageResult<()>) {
    match result {
        Err(StorageError::ConstraintViolation { detail }) => assert_eq!(detail, ERASED_DRAWER_WRITE_REFUSAL, "{label}"),
        other => panic!("{label}: expected the R-7 refusal, got {other:?}"),
    }
}

/// Send `row` through every path, each refused, and the drawer rows and the
/// ledger byte-identical after each.
pub(super) fn assert_every_path_refused(raw: &Arc<dyn Storage>, label: &str, row: &BTreeMap<String, TypedValue>) {
    let rows_before = drawer_rows(raw.as_ref(), ID);
    let ledger_before = ledger(raw.as_ref());
    for path in PATHS {
        let label = format!("{label} {path:?}");
        assert_refused(&label, send(raw, path, "drawers", row.clone()));
        assert_eq!(drawer_rows(raw.as_ref(), ID), rows_before, "{label}: the drawer rows are untouched");
        assert_eq!(ledger(raw.as_ref()), ledger_before, "{label}: the ledger is untouched");
    }
}

/// A peer's erase marker for `row`: the state tombstoned, the content gone,
/// `tombstonedAt` stamped, as a peer's expunge sends it.
pub(super) fn erase_marker(row: &BTreeMap<String, TypedValue>) -> BTreeMap<String, TypedValue> {
    let mut marker = row.clone();
    let adjective = match marker.get("adjectiveBitmap") { Some(TypedValue::Bitmap(b)) | Some(TypedValue::Int(b)) => *b, _ => 0 };
    marker.insert("adjectiveBitmap".into(), TypedValue::Bitmap((adjective & !63) | State::Tombstoned.raw_value()));
    marker.insert("content".into(), TypedValue::Text(String::new()));
    marker.insert("tombstonedAt".into(), TypedValue::Timestamp(NOW + 400));
    marker
}

/// The `drawer_id` of every ledger row, as stored.
pub(super) fn ledger_ids(raw: &dyn Storage) -> Vec<String> {
    ledger(raw).into_iter().map(|row| match row.get("drawer_id") {
        Some(TypedValue::Text(id)) => id.clone(),
        other => panic!("ledger drawer_id is not text: {other:?}"),
    }).collect()
}

/// A minimal estate, on InMemory or SQLite, with or without `erasure_ledger`.
/// Its drawers send no `adjectiveBitmap`, so no source re-grade (which reads
/// `kg_facts`) is planned; `tombstonedAt` is the erase marker. `_scratch` is
/// declared after `raw`, so the connection closes before the directory goes.
pub(super) struct Minimal { pub(super) raw: Arc<dyn Storage>, pub(super) _scratch: Option<ScratchDir> }

pub(super) fn minimal_schema(with_ledger: bool) -> SchemaDeclaration {
    let mut tables = vec![
        TableDeclaration::new("drawers", vec![
            ColumnDeclaration::text("id"), ColumnDeclaration::text("content"),
            ColumnDeclaration::timestamp("tombstonedAt").nullable(),
        ], vec!["id".to_string()]),
        TableDeclaration::new("notes", vec![ColumnDeclaration::text("id"), ColumnDeclaration::text("body")], vec!["id".to_string()]),
    ];
    if with_ledger {
        tables.push(TableDeclaration::new(LEDGER,
            vec![ColumnDeclaration::text("drawer_id"), ColumnDeclaration::text("erased_hlc")], vec!["drawer_id".to_string()]));
    }
    SchemaDeclaration::new("R7GuardTest", 1, tables)
}

pub(super) fn minimal_on(backend: Backend, with_ledger: bool) -> Minimal {
    let (raw, scratch): (Arc<dyn Storage>, Option<ScratchDir>) = match backend {
        Backend::InMemory => (Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())), None),
        Backend::Sqlite => {
            let scratch = ScratchDir::new("r7-min");
            let path = scratch.file("locus_r7_min.sqlite");
            let config = EstateConfiguration::new(Uuid::new_v4(), BackendConfiguration::Sqlite { path, busy_timeout_secs: 5.0 });
            (Arc::new(SqliteStorage::new(config).expect("create")), Some(scratch))
        }
    };
    raw.open(&minimal_schema(with_ledger)).expect("schema");
    Minimal { raw, _scratch: scratch }
}

pub(super) fn minimal_drawer(content: &str, tombstoned_at: Option<i64>) -> BTreeMap<String, TypedValue> {
    BTreeMap::from([
        ("id".to_string(), TypedValue::Text(ID.into())),
        ("content".to_string(), TypedValue::Text(content.into())),
        ("tombstonedAt".to_string(), tombstoned_at.map_or(TypedValue::Null, TypedValue::Timestamp)),
    ])
}

/// The sync-tagged tombstone paths: the seam itself, and the sensitivity
/// ceiling built over it.
#[derive(Debug, Clone, Copy)]
pub(super) enum Entry { Seam, Ceiling }

/// A peer's `delete_sync` of the drawer under every spelling of `id`.
pub(super) fn delete_sync(raw: &Arc<dyn Storage>, entry: Entry, id: &str) -> StorageResult<usize> {
    let all = StoragePredicate::In(Column::new("drawers", "id"), spellings(id));
    match entry {
        Entry::Seam => InboundSyncStorage::new(raw.clone(), crate::support::fixed_clock::fixed_clock()).row_store().delete_sync("drawers", &all),
        Entry::Ceiling => SensitivityFilteredStorage::new(raw.clone(), AdjectiveSensitivity::Elevated, crate::support::fixed_clock::fixed_clock())
            .row_store().delete_sync("drawers", &all),
    }
}

/// One more never-accepted drawer, its id with hex letters.
pub(super) const ID2: &str = "b4b4b4b4-c5d6-4e7f-8a9b-b4b4b4b4b4b4";

/// The sync-tagged tombstone routes: the seam and the ceiling over it, each
/// called directly (the seam opens the transaction) and inside a caller's
/// transaction block.
#[derive(Debug, Clone, Copy)]
pub(super) enum Route { Seam, SeamInTransaction, Ceiling, CeilingInTransaction }

pub(super) const ROUTES: [Route; 4] = [Route::Seam, Route::SeamInTransaction, Route::Ceiling, Route::CeilingInTransaction];

/// A peer's `delete_sync` on `drawers` with `predicate`, through `route`.
pub(super) fn delete_sync_by(raw: &Arc<dyn Storage>, route: Route, predicate: &StoragePredicate) -> StorageResult<usize> {
    let seam = InboundSyncStorage::new(raw.clone(), crate::support::fixed_clock::fixed_clock());
    let ceiling = SensitivityFilteredStorage::new(raw.clone(), AdjectiveSensitivity::Elevated, crate::support::fixed_clock::fixed_clock());
    let storage: &dyn Storage = match route { Route::Seam | Route::SeamInTransaction => &seam, _ => &ceiling };
    match route {
        Route::Seam | Route::Ceiling => storage.row_store().delete_sync("drawers", predicate),
        Route::SeamInTransaction | Route::CeilingInTransaction => {
            let mut deleted = Ok(0);
            let outer = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
                deleted = txn.row_store().delete_sync("drawers", predicate);
                deleted.clone().map(|_| ())
            });
            outer.and(deleted)
        }
    }
}

/// Every spelling of every id in `ids`, as one delete predicate.
pub(super) fn every_spelling(ids: &[&str]) -> StoragePredicate {
    StoragePredicate::In(Column::new("drawers", "id"), ids.iter().flat_map(|id| spellings(id)).collect())
}

/// Tombstone the drawer below the seam with no ledger entry: the state
/// tombstoned, the content gone, `tombstonedAt` stamped.
pub(super) fn tombstone_below_the_seam(raw: &dyn Storage, id: &str) {
    let held = drawer_rows(raw, id);
    let adjective = match held[0].get("adjectiveBitmap") { Some(TypedValue::Bitmap(b)) | Some(TypedValue::Int(b)) => *b, _ => 0 };
    raw.row_store().update("drawers", BTreeMap::from([
        ("adjectiveBitmap".to_string(), TypedValue::Bitmap((adjective & !63) | State::Tombstoned.raw_value())),
        ("content".to_string(), TypedValue::Text(String::new())),
        ("tombstonedAt".to_string(), TypedValue::Timestamp(NOW + 400)),
    ]), &StoragePredicate::In(Column::new("drawers", "id"), spellings(id))).unwrap();
}

/// The calls a [`Probe`] saw, in order: `table_exists <name>`, `begin` and `end`
/// around a transaction, and `delete_sync <table>` on either row store.
pub(super) type ProbeLog = Arc<std::sync::Mutex<Vec<String>>>;

/// A row store over a real one whose `query` of a table named in `failing`
/// returns that table's error, and whose `delete_sync` is logged.
pub(super) struct ProbeRows { pub(super) inner: Arc<dyn RowStore>, pub(super) failing: Vec<(String, StorageError)>, pub(super) log: ProbeLog }

impl ProbeRows {
    pub(super) fn fault(&self, t: &str) -> StorageResult<()> {
        match self.failing.iter().find(|(table, _)| table == t) { Some((_, error)) => Err(error.clone()), None => Ok(()) }
    }
}

impl RowStore for ProbeRows {
    fn insert(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { self.inner.insert(t, v) }
    fn upsert(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> { self.inner.upsert(t, v, c) }
    fn update(&self, t: &str, v: BTreeMap<String, TypedValue>, p: &StoragePredicate) -> StorageResult<usize> { self.inner.update(t, v, p) }
    fn delete(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> { self.inner.delete(t, p) }
    fn insert_sync(&self, t: &str, v: BTreeMap<String, TypedValue>) -> StorageResult<RowHandle> { self.inner.insert_sync(t, v) }
    fn upsert_sync(&self, t: &str, v: BTreeMap<String, TypedValue>, c: &[String]) -> StorageResult<RowHandle> {
        self.inner.upsert_sync(t, v, c)
    }
    fn delete_sync(&self, t: &str, p: &StoragePredicate) -> StorageResult<usize> {
        self.log.lock().unwrap().push(format!("delete_sync {t}"));
        self.inner.delete_sync(t, p)
    }
    fn query(&self, t: &str, p: Option<&StoragePredicate>, o: &[OrderClause], l: Option<usize>, f: Option<usize>)
        -> StorageResult<Vec<StorageRow>> {
        self.fault(t)?;
        self.inner.query(t, p, o, l, f)
    }
    fn count(&self, t: &str, p: Option<&StoragePredicate>) -> StorageResult<usize> { self.inner.count(t, p) }
}

pub(super) struct ProbeTransaction<'a> { pub(super) base: &'a dyn StorageTransaction, pub(super) failing: Vec<(String, StorageError)>, pub(super) log: ProbeLog }

impl StorageTransaction for ProbeTransaction<'_> {
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(ProbeRows { inner: self.base.row_store(), failing: self.failing.clone(), log: self.log.clone() })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.base.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.base.audit_log() }
}

/// A storage over a real InMemory one that logs `table_exists` and each
/// transaction's bounds, answers `table_exists` with the real answer or
/// `probe_error`, and hands out [`ProbeRows`], on the storage and in its blocks.
pub(super) struct Probe { pub(super) inner: Arc<dyn Storage>, pub(super) failing: Vec<(String, StorageError)>, pub(super) probe_error: Option<StorageError>, pub(super) log: ProbeLog }

impl Probe {
    pub(super) fn calls(&self) -> Vec<String> { self.log.lock().unwrap().clone() }
}

impl Storage for Probe {
    fn configuration(&self) -> &EstateConfiguration { self.inner.configuration() }
    fn row_store(&self) -> Arc<dyn RowStore> {
        Arc::new(ProbeRows { inner: self.inner.row_store(), failing: self.failing.clone(), log: self.log.clone() })
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> { self.inner.blob_store() }
    fn audit_log(&self) -> Arc<dyn AuditLog> { self.inner.audit_log() }
    fn observer(&self) -> Arc<dyn StorageObserver> { self.inner.observer() }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open(schema) }
    fn close(&self) -> StorageResult<()> { self.inner.close() }
    fn current_schema_version(&self) -> StorageResult<i32> { self.inner.current_schema_version() }
    fn rename_schema_kit(&self, old: &str, new: &str) -> StorageResult<SchemaKitRenameOutcome> { self.inner.rename_schema_kit(old, new) }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.migrate(schema) }
    fn table_exists(&self, name: &str) -> StorageResult<bool> {
        self.log.lock().unwrap().push(format!("table_exists {name}"));
        match &self.probe_error { Some(error) => Err(error.clone()), None => self.inner.table_exists(name) }
    }
    fn has_no_tables(&self) -> StorageResult<bool> { self.inner.has_no_tables() }
    fn transaction(&self, isolation: IsolationLevel, block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>)
        -> StorageResult<()> {
        self.log.lock().unwrap().push("begin".into());
        let (failing, log) = (self.failing.clone(), self.log.clone());
        self.inner.transaction(isolation, &mut |txn| {
            block(&ProbeTransaction { base: txn, failing: failing.clone(), log: log.clone() })
        })?;
        self.log.lock().unwrap().push("end".into());
        Ok(())
    }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing_for_upgrade(schema) }
    fn database_has_user_tables(&self) -> StorageResult<bool> { self.inner.database_has_user_tables() }
}

/// A [`Probe`] over a fresh InMemory estate with the minimal schema.
pub(super) fn probe(with_ledger: bool, failing: Vec<(String, StorageError)>, probe_error: Option<StorageError>) -> Arc<Probe> {
    let inner: Arc<dyn Storage> = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    inner.open(&minimal_schema(with_ledger)).expect("schema");
    Arc::new(Probe { inner, failing, probe_error, log: Arc::new(std::sync::Mutex::new(Vec::new())) })
}

pub(super) fn minimal_row(id: &str, content: &str, tombstoned_at: Option<i64>) -> BTreeMap<String, TypedValue> {
    let mut row = minimal_drawer(content, tombstoned_at);
    row.insert("id".into(), TypedValue::Text(id.into()));
    row
}

pub(super) fn by_id(id: &str) -> StoragePredicate { StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id.into())) }

/// The tombstone routes: the seam and the ceiling, each directly and inside a
/// caller's block.
#[derive(Debug, Clone, Copy)]
pub(super) enum Through { Seam, SeamInTransaction, Ceiling, CeilingInTransaction }

pub(super) const THROUGH: [Through; 4] = [Through::Seam, Through::SeamInTransaction, Through::Ceiling, Through::CeilingInTransaction];

/// The wrapper `through` reaches `raw` by: the seam, or the ceiling over it.
pub(super) fn wrapper(raw: &Arc<dyn Storage>, through: Through) -> Arc<dyn Storage> {
    match through {
        Through::Seam | Through::SeamInTransaction => Arc::new(InboundSyncStorage::new(raw.clone(), crate::support::fixed_clock::fixed_clock())),
        Through::Ceiling | Through::CeilingInTransaction =>
            Arc::new(SensitivityFilteredStorage::new(raw.clone(), AdjectiveSensitivity::Elevated, crate::support::fixed_clock::fixed_clock())),
    }
}

/// A peer's `delete_sync` of `table` rows `predicate` matches, through `through`.
pub(super) fn delete_through(raw: &Arc<dyn Storage>, through: Through, table: &str, predicate: &StoragePredicate) -> StorageResult<usize> {
    let storage = wrapper(raw, through);
    match through {
        Through::Seam | Through::Ceiling => storage.row_store().delete_sync(table, predicate),
        Through::SeamInTransaction | Through::CeilingInTransaction => {
            let mut deleted = Ok(0);
            let outer = storage.transaction(IsolationLevel::Serializable, &mut |txn| {
                deleted = txn.row_store().delete_sync(table, predicate);
                deleted.clone().map(|_| ())
            });
            outer.and(deleted)
        }
    }
}
