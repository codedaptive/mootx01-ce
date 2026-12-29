// The one support file of the fold_in_parity_tests suites (small-files rule 4): every fixture,
// fake, constant and assertion helper the suites use lives here, so it runs to 519 lines.

use super::*;

pub(super) const NOW: i64 = 1_700_000_000_000;
const PARENT: &str = "00000000-0000-4000-8000-000000000001";

pub(super) struct Fixture {
    pub(super) store: Arc<dyn DrawerStore>,
    pub(super) base: Arc<dyn Storage>,
    path: Option<std::path::PathBuf>,
    pub(super) prior: Drawer,
    pub(super) v2: Drawer,
    pub(super) constituents: Vec<Drawer>,
}
impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = self.base.close();
        if let Some(path) = &self.path { let _ = std::fs::remove_file(path); }
    }
}
pub(super) fn drawer(content: &str) -> Drawer {
    let mut d = Drawer::new(Uuid::new_v4().to_string(), content, PARENT,
        "fold-in-actor", NOW, "test-model-v1");
    d.udc_code = "001".into();
    d
}
/// Opens a fresh store on the requested backend and returns its backing file, if any.
fn open_store(sqlite: bool) -> (Arc<dyn DrawerStore>, Option<std::path::PathBuf>) {
    let path = sqlite.then(|| std::env::temp_dir().join(format!("fold-in-{}.sqlite", Uuid::new_v4())));
    let store: Arc<dyn DrawerStore> = match &path {
        Some(path) => Arc::new(SqliteDrawerStore::from_path(path.to_str().unwrap(), NOW, None, 5.0).unwrap()),
        None => Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap()),
    };
    (store, path)
}
pub(super) fn fixture(sqlite: bool, state: State) -> Fixture {
    fixture_with_prior_bits(sqlite, state, 0)
}
/// The standard fixture; `prior_bits` are extra operational bits on the prior vague drawer.
pub(super) fn fixture_with_prior_bits(sqlite: bool, state: State, prior_bits: i64) -> Fixture {
    let (store, path) = open_store(sqlite);
    fixture_on(store, path, state, prior_bits, Uuid::new_v4())
}
/// The standard fixture whose prior vague drawer sits in `lineage`, so a test can
/// assert the lineage's literal spelling in audit reasons.
pub(super) fn fixture_with_lineage(sqlite: bool, state: State, lineage: Uuid) -> Fixture {
    let (store, path) = open_store(sqlite);
    fixture_on(store, path, state, 0, lineage)
}
/// The standard fixture over an already-open store.
pub(super) fn fixture_on(store: Arc<dyn DrawerStore>, path: Option<std::path::PathBuf>, state: State,
    prior_bits: i64, lineage: Uuid) -> Fixture {
    let base = store.storage().unwrap();
    let constituents: Vec<_> = (0..3).map(|i| drawer(&format!("constituent {i}"))).collect();
    for d in &constituents { store.add_drawer(d, NOW).unwrap(); }
    let mut prior = drawer("prior vague");
    prior.operational_bitmap |= DrawerFeatureFlags::IS_VAGUE | prior_bits;
    prior.lineage_id = lineage;
    store.add_drawer(&prior, NOW).unwrap();
    set_state(&*base, &prior, state);
    let mut v2 = drawer("enlarged vague");
    v2.operational_bitmap |= DrawerFeatureFlags::IS_VAGUE;
    v2.lineage_id = prior.lineage_id;
    Fixture { store, base, path, prior, v2, constituents }
}
pub(super) fn set_state(base: &dyn Storage, d: &Drawer, state: State) {
    base.row_store().update("drawers", BTreeMap::from([("adjectiveBitmap".into(),
        TypedValue::Bitmap((d.adjective_bitmap & !63) | state.raw_value()))]),
        &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(d.id.clone()))).unwrap();
}
#[derive(Debug, PartialEq)]
pub(super) struct Snapshot { drawers: String, tunnels: String, audit: String, audit_count: usize }
pub(super) fn snapshot(f: &Fixture) -> Snapshot {
    let mut drawers = f.store.all_drawers().unwrap(); drawers.sort_by(|a,b| a.id.cmp(&b.id));
    let mut tunnels = f.store.all_tunnels().unwrap(); tunnels.sort_by(|a,b| a.id.cmp(&b.id));
    let events = f.base.audit_log().iterate(None, None, 10000).unwrap();
    Snapshot { drawers: format!("{drawers:?}"), tunnels: format!("{tunnels:?}"),
        audit: format!("{events:?}"), audit_count: f.base.audit_log().count().unwrap() }
}
pub(super) fn fold(f: &Fixture) -> Result<(), LocusKitError> {
    let ids: Vec<_> = f.constituents.iter().map(|d| d.id.as_str()).collect();
    f.store.fold_in_transactionally(&f.v2, &f.prior.id, &ids, "fold-in-actor", NOW + 1000)
}
pub(super) fn assert_unchanged(f: &Fixture, before: Snapshot, state: State) {
    let after = snapshot(f);
    let v2_absent = f.store.get_drawer(&f.v2.id).unwrap().is_none();
    let prior_unchanged = f.store.get_drawer(&f.prior.id).unwrap().unwrap().state() == state;
    let bitmaps_unchanged = f.constituents.iter().all(|d| {
        let stored = f.store.get_drawer(&d.id).unwrap().unwrap();
        stored.operational_bitmap == d.operational_bitmap
            && stored.operational_bitmap & DrawerFeatureFlags::REPRESENTED_BY_VAGUE == 0
    });
    assert!(before == after && v2_absent && prior_unchanged && bitmaps_unchanged,
        "rollback violated: v2_absent={v2_absent}, prior_unchanged={prior_unchanged}, constituent_bitmaps_unchanged={bitmaps_unchanged}, drawers_unchanged={}, tunnels_unchanged={}, audit_unchanged={}, audit_count={} -> {}",
        before.drawers == after.drawers, before.tunnels == after.tunnels,
        before.audit == after.audit, before.audit_count, after.audit_count);
}
pub(super) fn run_backends(op: impl Fn(bool) + std::panic::RefUnwindSafe) {
    let mut failures = Vec::new();
    for sqlite in [false, true] {
        let name = if sqlite { "SQLite" } else { "InMemory" };
        match std::panic::catch_unwind(|| op(sqlite)) {
            Ok(()) => eprintln!("{name}: PASS"),
            Err(error) => {
                let text = error.downcast_ref::<String>().map(String::as_str)
                    .or_else(|| error.downcast_ref::<&str>().copied()).unwrap_or("non-string panic");
                eprintln!("{name}: FAIL: {text}");
                failures.push(name);
            }
        }
    }
    assert!(failures.is_empty(), "backend failures: {failures:?}");
}

// ─── Consolidation and fold-in parity (LOCUSKIT_SPEC § 5 B-2, R-222) ───

/// Serialises tests that install the process-wide Intellectus sink.
static TELEMETRY_LOCK: OnceLock<Mutex<()>> = OnceLock::new();

pub(super) fn telemetry_lock() -> MutexGuard<'static, ()> {
    match TELEMETRY_LOCK.get_or_init(|| Mutex::new(())).lock() {
        Ok(guard) => guard,
        Err(poison) => poison.into_inner(),
    }
}

/// Records every Intellectus sample so a test can count capture emissions per estate.
pub(super) struct CapturingSink { samples: Mutex<Vec<StatSample>> }
impl CapturingSink {
    pub(super) fn new() -> Self { CapturingSink { samples: Mutex::new(Vec::new()) } }
    pub(super) fn capture_emissions(&self, estate_tag: &str) -> usize {
        self.samples.lock().unwrap().iter().filter(|s| match s {
            StatSample::Metric { name, tags, .. } => name == "locuskit.drawer.capture_count"
                && tags.get("estate").map(String::as_str) == Some(estate_tag),
            _ => false,
        }).count()
    }
}
impl StatsSink for CapturingSink {
    fn receive(&self, sample: StatSample) { self.samples.lock().unwrap().push(sample); }
}

/// Installs the capturing sink for one test and restores the no-op sink on drop.
pub(super) struct TelemetryScope;
impl TelemetryScope {
    pub(super) fn install(sink: Arc<CapturingSink>) -> Self {
        Intellectus::install(sink);
        Intellectus::set_enabled(true);
        TelemetryScope
    }
}
impl Drop for TelemetryScope {
    fn drop(&mut self) {
        Intellectus::set_enabled(false);
        Intellectus::install(Arc::new(NoOpSink));
    }
}

/// An estate on one backend, with the store and base storage it sits on.
pub(super) struct EstateFixture {
    pub(super) estate: Estate,
    pub(super) store: Arc<dyn DrawerStore>,
    pub(super) base: Arc<dyn Storage>,
    path: Option<std::path::PathBuf>,
}
impl Drop for EstateFixture {
    fn drop(&mut self) {
        let _ = self.base.close();
        if let Some(path) = &self.path { let _ = std::fs::remove_file(path); }
    }
}
pub(super) fn estate_fixture(sqlite: bool) -> EstateFixture {
    let (store, path) = open_store(sqlite);
    let base = store.storage().unwrap();
    let estate = Estate::create(store.clone(), OwnerCredentials::new("fold-in-owner"), None).unwrap();
    EstateFixture { estate, store, base, path }
}
/// Captures a voiced drawer through the sanctioned Estate path, so its node and containers exist.
pub(super) fn captured(estate: &Estate, content: &str) -> Drawer {
    let frame = CaptureFrame::new(content, CaptureChannel::Voiced, "v1-room",
        LatticeAnchor::udc("004"), "fold-in-actor", "test-model-v1");
    estate.capture(frame, NOW).unwrap()
}
/// Each bit of `d` that the room or wing aggregate fails to cover, read without reopening the store.
pub(super) fn coverage_gaps(store: &dyn DrawerStore, d: &Drawer) -> Vec<String> {
    let names = store.resolve_node_names(&[d.parent_node_id.clone()]).unwrap();
    let (wing, room) = names.get(&d.parent_node_id).expect("parent node must resolve").clone();
    let mut gaps = Vec::new();
    for (level, room_name) in [("room", room.as_str()), ("wing", "")] {
        let Some(fp) = store.get_container_fingerprint(&wing, room_name).unwrap() else {
            gaps.push(format!("{level} aggregate missing"));
            continue;
        };
        if fp.adjective & d.adjective_bitmap != d.adjective_bitmap { gaps.push(format!("{level} adjective")); }
        if fp.operational & d.operational_bitmap != d.operational_bitmap { gaps.push(format!("{level} operational")); }
        if fp.provenance & d.provenance != d.provenance { gaps.push(format!("{level} provenance")); }
    }
    gaps
}
pub(super) fn represented_by_vague(store: &dyn DrawerStore, id: &str) -> bool {
    store.get_drawer(id).unwrap().unwrap().operational_bitmap & DrawerFeatureFlags::REPRESENTED_BY_VAGUE != 0
}

// ─── R-258: vault-floor timing (item 1), reused-lineage refusal (item 2), supersedes tunnel (item 3), coverage after commit (LOCUSKIT_SPEC § 5 B-2) ───

/// The fixed refusal a consolidation into a lineage holding a living drawer carries (R-258 item 2).
pub(super) const LIVING_LINEAGE_REFUSAL: &str = "consolidation into a lineage that already holds a living drawer; fold-in is the only supersession of a vague item";

/// The drawer whose bit 30 the next transaction raises, with the full operational bitmap to write.
pub(super) type Mark = Arc<Mutex<Option<(String, i64)>>>;

/// Raises an armed vault-class mark through the inner storage when a transaction opens (R-258 item 1).
/// The write is an autocommitted row update made after the call has started and before the bracket
/// opens: a floor read taken before the call cannot see it, and a read inside the bracket can.
pub(super) struct VaultMarkStorage {
    pub(super) inner: Arc<dyn Storage>,
    pub(super) mark: Mark,
}

impl Storage for VaultMarkStorage {
    fn configuration(&self) -> &EstateConfiguration {
        self.inner.configuration()
    }
    fn has_no_tables(&self) -> StorageResult<bool> {
        self.inner.has_no_tables()
    }
    fn encryption_pending(&self) -> bool {
        self.inner.encryption_pending()
    }
    fn row_store(&self) -> Arc<dyn RowStore> {
        self.inner.row_store()
    }
    fn blob_store(&self) -> Arc<dyn BlobStore> {
        self.inner.blob_store()
    }
    fn audit_log(&self) -> Arc<dyn AuditLog> {
        self.inner.audit_log()
    }
    fn observer(&self) -> Arc<dyn StorageObserver> {
        self.inner.observer()
    }
    fn open(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.open(schema)
    }
    fn close(&self) -> StorageResult<()> {
        self.inner.close()
    }
    fn current_schema_version(&self) -> StorageResult<i32> {
        self.inner.current_schema_version()
    }
    fn current_schema_version_for(&self, kit_id: &str) -> StorageResult<i32> {
        self.inner.current_schema_version_for(kit_id)
    }
    fn rename_schema_kit(&self, old_kit_id: &str, new_kit_id: &str) -> StorageResult<SchemaKitRenameOutcome> {
        self.inner.rename_schema_kit(old_kit_id, new_kit_id)
    }
    fn migrate(&self, schema: &SchemaDeclaration) -> StorageResult<()> {
        self.inner.migrate(schema)
    }
    fn transaction(
        &self,
        isolation: IsolationLevel,
        block: &mut dyn FnMut(&dyn StorageTransaction) -> StorageResult<()>,
    ) -> StorageResult<()> {
        let pending = self.mark.lock().unwrap().take();
        if let Some((id, bitmap)) = pending {
            self.inner.row_store().update("drawers",
                BTreeMap::from([("operationalBitmap".to_string(), TypedValue::Bitmap(bitmap))]),
                &StoragePredicate::Eq(Column::new("drawers", "id"), TypedValue::Text(id)))?;
        }
        self.inner.transaction(isolation, block)
    }
    fn open_existing(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing(schema) }
    fn open_existing_for_upgrade(&self, schema: &SchemaDeclaration) -> StorageResult<()> { self.inner.open_existing_for_upgrade(schema) }
    fn database_has_user_tables(&self) -> StorageResult<bool> { self.inner.database_has_user_tables() }
}

/// A fresh storage on one backend, with its backing file if any.
fn plain_storage(sqlite: bool) -> (Arc<dyn Storage>, Option<std::path::PathBuf>) {
    let path = sqlite.then(|| std::env::temp_dir().join(format!("fold-in-storage-{}.sqlite", Uuid::new_v4())));
    let storage: Arc<dyn Storage> = match &path {
        Some(path) => Arc::new(SqliteStorage::new(EstateConfiguration::new(Uuid::new_v4(),
            BackendConfiguration::Sqlite { path: path.to_string_lossy().into_owned(), busy_timeout_secs: 5.0 })).unwrap()),
        None => Arc::new(InMemoryStorage::with_estate(Uuid::new_v4())),
    };
    (storage, path)
}

/// A store over storage that raises the armed mark. SQLite runs through `InMemoryDrawerStore`
/// because `SqliteDrawerStore` has no constructor that takes a `Storage`.
pub(super) fn marked_store(sqlite: bool, mark: Mark) -> (Arc<dyn DrawerStore>, Option<std::path::PathBuf>) {
    let (inner, path) = plain_storage(sqlite);
    let storage: Arc<dyn Storage> = Arc::new(VaultMarkStorage { inner, mark });
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_dyn_storage(storage, NOW, None).unwrap());
    (store, path)
}

/// Arms the mark: the next transaction raises bit 30 on `id` and keeps its other bits.
pub(super) fn arm_mark(f: &Fixture, mark: &Mark, id: &str) {
    let current = f.store.get_drawer(id).unwrap().unwrap().operational_bitmap;
    *mark.lock().unwrap() = Some((id.to_string(), current | DrawerFeatureFlags::IS_VAULT_CLASS));
}

/// Every drawer's bitmaps and state, and the tunnel and audit counts, read at one point.
pub(super) struct Footprint {
    drawers: BTreeMap<String, (i64, i64, State)>,
    tunnels: usize,
    audit: usize,
}
pub(super) fn footprint(f: &Fixture) -> Footprint {
    Footprint {
        drawers: f.store.all_drawers().unwrap().into_iter()
            .map(|d| (d.id.clone(), (d.operational_bitmap, d.adjective_bitmap, d.state()))).collect(),
        tunnels: f.store.all_tunnels().unwrap().len(),
        audit: f.base.audit_log().count().unwrap(),
    }
}
/// What a refused call left behind. A drawer may gain only the mark on `marked`; nothing else may change.
pub(super) fn footprint_violations(before: &Footprint, after: &Footprint, marked: Option<&str>) -> Vec<String> {
    let mut violations = Vec::new();
    for id in after.drawers.keys().filter(|id| !before.drawers.contains_key(*id)) {
        violations.push(format!("drawer {id} was written"));
    }
    for (id, (op, adj, state)) in &before.drawers {
        let Some((op_after, adj_after, state_after)) = after.drawers.get(id) else {
            violations.push(format!("drawer {id} disappeared"));
            continue;
        };
        let expected = if marked == Some(id.as_str()) { op | DrawerFeatureFlags::IS_VAULT_CLASS } else { *op };
        if *op_after != expected {
            violations.push(format!("drawer {id} operational bitmap {op_after:#x}, expected {expected:#x}"));
        }
        if op_after & DrawerFeatureFlags::REPRESENTED_BY_VAGUE != 0 && op & DrawerFeatureFlags::REPRESENTED_BY_VAGUE == 0 {
            violations.push(format!("bit 21 set on drawer {id}"));
        }
        if adj_after != adj { violations.push(format!("drawer {id} adjective bitmap changed")); }
        if state_after != state { violations.push(format!("drawer {id} state {state_after:?}, was {state:?}")); }
    }
    if after.tunnels != before.tunnels {
        violations.push(format!("tunnel count {} -> {}", before.tunnels, after.tunnels));
    }
    if after.audit != before.audit {
        violations.push(format!("audit count {} -> {}", before.audit, after.audit));
    }
    violations
}

/// A constituent id that names no drawer. The fixed value is a v4-shaped UUID no fixture drawer carries.
pub(super) const MISSING_CONSTITUENT_ID: &str = "00000000-0000-4000-8000-00000000dead";

/// An estate whose storage faults `container_fingerprints` reads while the returned cell is armed.
pub(super) fn faulting_estate(sqlite: bool) -> (EstateFixture, FaultCell) {
    let (inner, path) = plain_storage(sqlite);
    let cell = FaultCell::for_table("container_fingerprints");
    let storage: Arc<dyn Storage> = Arc::new(FaultingStorage::new(inner.clone(), cell.clone()));
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_dyn_storage(storage, NOW, None).unwrap());
    let estate = Estate::create(store.clone(), OwnerCredentials::new("fold-in-owner"), None).unwrap();
    (EstateFixture { estate, store, base: inner, path }, cell)
}
/// The error an armed coverage fault raises.
pub(super) fn coverage_fault() -> StorageError {
    StorageError::BackendUnavailable { reason: "injected coverage refusal after the source commit".to_string() }
}

fn coverage_refusal_violations(label: &str, refused: bool, committed: bool, emitted: usize) -> Vec<String> {
    let mut violations = Vec::new();
    if !refused { violations.push(format!("{label}: coverage failure did not refuse the call")); }
    if !committed { violations.push(format!("{label}: source drawer not committed")); }
    if emitted != 1 { violations.push(format!("{label}: capture_emissions={emitted} (want 1)")); }
    violations
}
pub(super) fn plain_capture_coverage_refusal(sqlite: bool, sink: &CapturingSink) -> Vec<String> {
    let (e, cell) = faulting_estate(sqlite);
    let tag = e.store.read_manifest().unwrap().estate_uuid;
    captured(&e.estate, "coverage primer");
    let before = sink.capture_emissions(&tag);
    cell.arm(coverage_fault());
    let frame = CaptureFrame::new("coverage refusal capture", CaptureChannel::Voiced, "v1-room",
        LatticeAnchor::udc("004"), "fold-in-actor", "test-model-v1");
    let result = e.estate.capture(frame, NOW + 1_000);
    cell.disarm();
    let committed = e.store.all_drawers().unwrap().iter().any(|d| d.content == "coverage refusal capture");
    coverage_refusal_violations("plain capture", result.is_err(), committed, sink.capture_emissions(&tag) - before)
}
pub(super) fn consolidation_coverage_refusal(sqlite: bool, sink: &CapturingSink) -> Vec<String> {
    let (e, cell) = faulting_estate(sqlite);
    let tag = e.store.read_manifest().unwrap().estate_uuid;
    let constituents: Vec<Drawer> = (0..3).map(|i| captured(&e.estate, &format!("constituent {i}"))).collect();
    let mut vague = Drawer::new(Uuid::new_v4().to_string(), "coverage refusal vague",
        constituents[0].parent_node_id.as_str(), "fold-in-actor", NOW, "test-model-v1");
    vague.operational_bitmap |= DrawerFeatureFlags::IS_VAGUE;
    let ids: Vec<&str> = constituents.iter().map(|d| d.id.as_str()).collect();
    let before = sink.capture_emissions(&tag);
    cell.arm(coverage_fault());
    let result = e.estate.consolidate_transactionally(&vague, &ids, "fold-in-actor", NOW + 1_000);
    cell.disarm();
    let committed = e.store.get_drawer(&vague.id).unwrap().is_some();
    coverage_refusal_violations("consolidation", result.is_err(), committed, sink.capture_emissions(&tag) - before)
}
pub(super) fn fold_in_coverage_refusal(sqlite: bool, sink: &CapturingSink) -> Vec<String> {
    let (e, cell) = faulting_estate(sqlite);
    let tag = e.store.read_manifest().unwrap().estate_uuid;
    let constituents: Vec<Drawer> = (0..3).map(|i| captured(&e.estate, &format!("constituent {i}"))).collect();
    let parent = constituents[0].parent_node_id.clone();
    let mut prior = Drawer::new(Uuid::new_v4().to_string(), "coverage refusal prior", parent.as_str(),
        "fold-in-actor", NOW, "test-model-v1");
    prior.operational_bitmap |= DrawerFeatureFlags::IS_VAGUE;
    e.store.add_drawer(&prior, NOW).unwrap();
    set_state(&*e.base, &prior, State::Active);
    let mut v2 = Drawer::new(Uuid::new_v4().to_string(), "coverage refusal v2", parent.as_str(),
        "fold-in-actor", NOW, "test-model-v1");
    v2.lineage_id = prior.lineage_id;
    v2.operational_bitmap |= DrawerFeatureFlags::IS_VAGUE;
    let ids: Vec<&str> = constituents.iter().map(|d| d.id.as_str()).collect();
    let before = sink.capture_emissions(&tag);
    cell.arm(coverage_fault());
    let result = e.estate.fold_in_transactionally(&v2, &prior.id, &ids, "fold-caller", NOW + 2_000);
    cell.disarm();
    let committed = e.store.get_drawer(&v2.id).unwrap().is_some();
    coverage_refusal_violations("fold-in", result.is_err(), committed, sink.capture_emissions(&tag) - before)
}

/// Consolidation refused by the vault floor writes nothing (bit 30 required).
pub(super) fn consolidation_vault_refusal(sqlite: bool) -> Vec<String> {
    let f = fixture(sqlite, State::Active);
    let mut imported = drawer("imported constituent");
    imported.operational_bitmap = (imported.operational_bitmap & !0x3F) | CaptureChannel::ImportedFile.raw_value();
    imported.added_by = "vault-author".into();
    f.store.add_drawer(&imported, NOW).unwrap();
    let mut vague = drawer("unmarked vague");
    vague.operational_bitmap |= DrawerFeatureFlags::IS_VAGUE;
    let ids: Vec<&str> = vec![imported.id.as_str(), f.constituents[1].id.as_str(), f.constituents[2].id.as_str()];
    let result = f.store.consolidate_transactionally(&vague, &ids, "fold-in-actor", NOW);
    let mut violations = Vec::new();
    if !matches!(&result, Err(LocusKitError::InvalidContent(reason)) if reason.contains("bit 30")) {
        violations.push(format!("consolidation refusal wrong: {result:?}"));
    }
    if f.store.get_drawer(&vague.id).unwrap().is_some() {
        violations.push("consolidation wrote the vague drawer".to_string());
    }
    let prefix = format!("_consolidated_from:{}:", vague.id);
    if f.store.all_tunnels().unwrap().iter().any(|t| t.id.starts_with(&prefix)) {
        violations.push("consolidation wrote a _consolidated_from tunnel".to_string());
    }
    if ids.iter().any(|id| represented_by_vague(&*f.store, id)) {
        violations.push("consolidation set bit 21 on a constituent".to_string());
    }
    violations
}

/// Fold-in refused by the vault floor writes nothing and leaves the prior active.
pub(super) fn fold_in_vault_refusal(sqlite: bool) -> Vec<String> {
    let f = fixture_with_prior_bits(sqlite, State::Active, DrawerFeatureFlags::IS_VAULT_CLASS);
    let before = snapshot(&f);
    let result = fold(&f);
    let mut violations = Vec::new();
    if !matches!(&result, Err(LocusKitError::InvalidContent(reason)) if reason.contains("bit 30")) {
        violations.push(format!("fold-in refusal wrong: {result:?}"));
    }
    if f.store.get_drawer(&f.v2.id).unwrap().is_some() {
        violations.push("fold-in wrote v2".to_string());
    }
    if f.store.get_drawer(&f.prior.id).unwrap().unwrap().state() != State::Active {
        violations.push("fold-in changed the prior's state".to_string());
    }
    let prefix = format!("_consolidated_from:{}:", f.v2.id);
    if f.store.all_tunnels().unwrap().iter().any(|t| t.id.starts_with(&prefix)) {
        violations.push("fold-in wrote a _consolidated_from tunnel".to_string());
    }
    if f.constituents.iter().any(|d| represented_by_vague(&*f.store, &d.id)) {
        violations.push("fold-in set bit 21 on a constituent".to_string());
    }
    if !f.store.audit_events_for_row(&f.v2.id).unwrap().is_empty() {
        violations.push("fold-in appended an audit row for v2".to_string());
    }
    if snapshot(&f) != before {
        violations.push("fold-in changed the store snapshot".to_string());
    }
    violations
}

pub(super) fn success(sqlite: bool, state: State) {
    let f = fixture(sqlite, state);
    fold(&f).unwrap();
    assert!(f.store.get_drawer(&f.v2.id).unwrap().is_some());
    assert_eq!(f.store.get_drawer(&f.prior.id).unwrap().unwrap().state(), State::Superseded);
    let tunnels = f.store.all_tunnels().unwrap();
    let supersedes: Vec<_> = tunnels.iter().filter(|t| t.kind == TunnelKind::Supersedes).collect();
    assert_eq!(supersedes.len(), 1);
    assert_eq!(supersedes[0].source_drawer_id.as_deref(), Some(f.v2.id.as_str()));
    assert_eq!(supersedes[0].target_drawer_id.as_deref(), Some(f.prior.id.as_str()));
    let consolidated: Vec<_> = tunnels.iter().filter(|t| t.label == "_consolidated_from").collect();
    assert_eq!(consolidated.len(), 3);
    for d in &f.constituents {
        assert_eq!(consolidated.iter().filter(|t| t.source_drawer_id.as_deref() == Some(f.v2.id.as_str())
            && t.target_drawer_id.as_deref() == Some(d.id.as_str())).count(), 1);
        assert_ne!(f.store.get_drawer(&d.id).unwrap().unwrap().operational_bitmap
            & DrawerFeatureFlags::REPRESENTED_BY_VAGUE, 0);
    }
}

/// A consolidation whose vague lineage holds a living drawer is refused, and nothing is written.
/// The fixture's prior is that living drawer, in `state`.
pub(super) fn consolidation_into_living_lineage_refused(state: State) {
    run_backends(|sqlite| {
        let f = fixture(sqlite, state);
        let mut vague = drawer("vague into a living lineage");
        vague.operational_bitmap |= DrawerFeatureFlags::IS_VAGUE;
        vague.lineage_id = f.prior.lineage_id;
        let ids: Vec<&str> = f.constituents.iter().map(|d| d.id.as_str()).collect();
        let before = footprint(&f);
        let result = f.store.consolidate_transactionally(&vague, &ids, "fold-in-actor", NOW);
        let after = footprint(&f);
        let mut violations = footprint_violations(&before, &after, None);
        if !matches!(&result, Err(LocusKitError::InvalidContent(reason)) if reason == LIVING_LINEAGE_REFUSAL) {
            violations.push(format!("consolidation refusal wrong: {result:?}"));
        }
        assert!(violations.is_empty(), "living-lineage refusal in {state:?}: {}", violations.join("; "));
    });
}
