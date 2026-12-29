//! Shared setup for the re-derivation pass tests: a fixture SQLite estate, settled sources,
//! typed results accepted under a given revision, and a snapshot of every row the pass could write.
use std::collections::BTreeMap;
use std::sync::Arc;

use fact_extraction_kit::FactShapeCatalog;
use genius_locus_kit::derivations::{DerivationAcceptancePolicy, DerivationCoverage, DerivationDisposition,
    DerivationIdentity, DerivationOutcome, DerivationResult, DerivationSourceSnapshot, DerivationStore,
    FactDerivationAdapter, SourceByteRange, SourceRevision, WorkKey};
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::MigrationChainExt;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::{IsolationLevel, Storage, TypedValue};
use uuid::Uuid;

pub(super) const NOW: i64 = 1_790_000_000_000;

/// One estate database in a directory of its own, removed on drop.
pub(super) struct TempDb(pub(super) String, std::path::PathBuf);
impl TempDb {
    pub(super) fn new() -> Self {
        let dir = std::env::temp_dir().join(format!("typed-fact-rederive-{}", Uuid::new_v4()));
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir.join("estate.sqlite").to_string_lossy().into_owned(), dir)
    }
}
impl Drop for TempDb { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.1); } }

pub(super) struct Fixture {
    pub(super) store: Arc<SqliteDrawerStore>,
    pub(super) storage: Arc<dyn Storage>,
    pub(super) coordinator: EstateCoordinator,
    pub(super) handle: genius_locus_kit::EstateHandle,
    pub(super) estate_id: String,
    _db: TempDb,
}

pub(super) fn fixture() -> Fixture {
    let db = TempDb::new();
    let new_database = genius_locus_kit::estate_database_classifier::sqlite_file(std::path::Path::new(&db.0))
        .expect("classify the estate path")
        .expect("an absent path is a new database");
    let store = Arc::new(SqliteDrawerStore::from_path(&db.0, NOW, None, 5.0).expect("SQLite estate"));
    let storage = store.storage().expect("estate storage");
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(Arc::clone(&store) as Arc<dyn DrawerStore>,
        OwnerCredentials::new("typed-fact-rederive"), 0, 100).expect("open coordinator");
    coordinator.create_current_layout(&handle, new_database, NOW).expect("current schema");
    let estate_id = Uuid::from_bytes(handle.estate_uuid).to_string();
    Fixture { store, storage, coordinator, handle, estate_id, _db: db }
}

/// A captured source whose fact extraction is settled (bit 28 set).
pub(super) fn settled_source(f: &mut Fixture, body: &str) -> String {
    let id = f.coordinator.capture(&f.handle,
        CaptureFrame::new(body, CaptureChannel::Typed, "facts", LatticeAnchor::udc("000"), "rederive", "test-v1"), NOW)
        .expect("capture source").id;
    assert_eq!(f.store.set_facts_extracted_at(&id, NOW).unwrap(), 1);
    id
}

pub(super) fn operational(f: &Fixture, id: &str) -> i64 { f.store.get_drawer(id).unwrap().unwrap().operational_bitmap }

/// A complete-empty typed fact result for `id` under `revision`, accepted as
/// a pre-2S21j Rust build accepted its own publication. `text` names the
/// content the result's source revision records (the drawer's own unless a
/// test says otherwise).
pub(super) fn accept_typed(f: &Fixture, id: &str, text: &str, revision: &str) -> DerivationResult {
    accept_typed_outcome(f, id, id, text, revision, DerivationOutcome::CompleteEmpty)
}

/// `accept_typed` with `outcome`, the result's source revision naming the
/// drawer `id` as `source_id` (a peer's spelling of it, or `id` itself); a
/// partial result covers the first half of the text and is not complete.
pub(super) fn accept_typed_outcome(f: &Fixture, id: &str, source_id: &str, text: &str, revision: &str, outcome: DerivationOutcome)
    -> DerivationResult {
    let drawer = f.store.get_drawer(id).unwrap().unwrap();
    let source = SourceRevision::new(&f.estate_id, source_id, DerivationIdentity::content_digest(text),
        format!("content-kind:{}", drawer.content_kind().raw_value()));
    let work = WorkKey::new(source.clone(), FactDerivationAdapter::TASK_ID, FactDerivationAdapter::TYPED_SEMANTIC_RECIPE_ID,
        FactShapeCatalog::CATALOG_ID, revision);
    let shapes: Vec<String> = FactShapeCatalog::SHAPES.iter().map(|shape| shape.id.into()).collect();
    let complete = outcome != DerivationOutcome::Partial;
    let n = if complete { text.len() as i64 } else { text.len() as i64 / 2 };
    let coverage = DerivationCoverage::new(shapes.clone(),
        shapes.iter().map(|shape| (shape.clone(), vec![SourceByteRange::new(0, n)])).collect(), vec![], complete, None);
    let result = DerivationResult::new(work.clone(), "local", "extractor@1", "extractor-recipe", "extractor-profile",
        outcome, coverage, vec![], NOW).unwrap();
    let store = DerivationStore::new(Arc::clone(&f.storage));
    store.stage(&result).unwrap();
    if !complete {
        // An accepted partial publication carries its fact artifacts; the pass
        // reads only the pointer's result id and the result's envelope, so the
        // staged envelope and a pointer row stand in for one.
        f.storage.row_store().insert("derivation_acceptance", BTreeMap::from([
            ("id".to_string(), TypedValue::Text(format!("partial-{}", result.result_id))),
            ("work_key_digest".to_string(), TypedValue::Text(work.digest().unwrap())),
            ("result_id".to_string(), TypedValue::Text(result.result_id.clone())),
            ("result_digest".to_string(), TypedValue::Text(result.result_digest.clone())),
            ("source_revision_digest".to_string(), TypedValue::Text(work.source_revision.digest().unwrap())),
            ("quality_rank".to_string(), TypedValue::Int(1)),
            ("outcome".to_string(), TypedValue::Text("partial".into()))])).unwrap();
        return result;
    }
    let policy = DerivationAcceptancePolicy::new(&work.task_id, &work.semantic_recipe_id, &work.catalog_id,
        &work.target_policy_revision, BTreeMap::from([("extractor-profile".to_string(), 1)]));
    let snapshot = DerivationSourceSnapshot::new(source, text, true, true);
    let preparation = store.prepare(&result.result_id, Some(&snapshot), &policy, None).unwrap();
    let prepared = preparation.prepared.unwrap_or_else(|| panic!("not ready: {:?}", preparation.reason));
    f.storage.transaction(IsolationLevel::Serializable, &mut |tx| {
        assert_eq!(DerivationStore::commit(&prepared, &snapshot, tx.row_store().as_ref()).unwrap(), DerivationDisposition::Accepted);
        Ok(())
    }).unwrap();
    result
}

/// Every derivation row, every drawer's bitmap and every fact row, to show
/// the pass writes nothing but the bits it reports.
pub(super) fn snapshot(f: &Fixture) -> (usize, usize, Vec<(String, TypedValue)>, usize) {
    let rows = f.storage.row_store();
    let bitmaps = rows.query_projected("drawers", &["id", "operationalBitmap"], None, &[], None, None).unwrap().into_iter()
        .map(|row| match (row.get("id"), row.get("operationalBitmap")) {
            (Some(TypedValue::Text(id)), Some(bitmap)) => (id.clone(), bitmap.clone()),
            other => panic!("drawer row {other:?}"),
        }).collect();
    (rows.count("derivation_results", None).unwrap(), rows.count("derivation_acceptance", None).unwrap(), bitmaps,
     rows.count("kg_facts", None).unwrap())
}
