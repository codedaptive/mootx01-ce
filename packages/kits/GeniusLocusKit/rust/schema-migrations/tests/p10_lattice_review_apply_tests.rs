// codechi:test rit
use std::{collections::{BTreeMap, BTreeSet}, sync::Arc};
use genius_locus_kit::{lattice_scoring::{LatticeApplyDisposition, LatticeApplyRequest},
    lattice_suggestion_adapter::LatticeScorePolicy, EstateCoordinator};
use genius_locus_kit_migrations::MigrationChainExt;
use lattice_lib::lattice_scoring::{LatticeLabel, LatticeLabelCatalog, LatticeScore,
    LatticeScoreKind, LatticeScoreRequest, LatticeScoreResult, LatticeScorer};
use locus_kit::{drawer_store::DrawerStore, drawer_store_sqlite::SqliteDrawerStore,
    drawer_operational::CaptureChannel, estate_types::{LatticeAnchor, OwnerCredentials},
    frames::CaptureFrame};
use uuid::Uuid;

const NOW: i64 = 1_790_000_000_000;
/// One estate database in a directory of its own, removed on drop. The
/// lattice-score drain lease is a file beside the database
/// (`QueueCheckpointStore::acquire_drain_lease` places it in the database's
/// parent directory), so two fixtures whose databases share `temp_dir()`
/// contend for one lease when the harness runs the tests in parallel, and the
/// loser's `run_lattice_score_batch` returns an empty report. One directory per
/// fixture is one lease per estate, as in the product.
struct TempDb { dir: std::path::PathBuf, path: String }
impl TempDb { fn new() -> Self {
    let dir = std::env::temp_dir().join(format!("p10-filing-{}", Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("estate.sqlite").to_string_lossy().into_owned();
    Self { dir, path }
} }
impl Drop for TempDb { fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.dir); } }
struct Fixture { coordinator: EstateCoordinator, store: Arc<SqliteDrawerStore>,
    handle: genius_locus_kit::EstateHandle, _db: TempDb }
fn fixture() -> Fixture {
    let db = TempDb::new();
    let new_database = genius_locus_kit::estate_database_classifier::sqlite_file(std::path::Path::new(&db.path))
        .unwrap()
        .expect("an absent path is a new database");
    let store = Arc::new(SqliteDrawerStore::from_path(&db.path, NOW, None, 5.0).unwrap());
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(Arc::clone(&store) as Arc<dyn DrawerStore>,
        OwnerCredentials::new("p10-filing-owner"), 0, 100).unwrap();
    coordinator.create_current_layout(&handle, new_database, NOW).unwrap();
    Fixture { coordinator, store, handle, _db: db }
}
fn catalog() -> LatticeLabelCatalog {
    LatticeLabelCatalog::new("p10-test-fdc-catalog", &"a".repeat(64), "en", 1, vec![
        LatticeLabel::new("500", "fdc:500", "Science", vec!["000".into(), "500".into()]),
        LatticeLabel::new("600", "fdc:600", "Technology", vec!["000".into(), "600".into()]),
    ])
}
fn policy() -> LatticeScorePolicy { LatticeScorePolicy { catalog_id: catalog().catalog_id,
    policy_revision: "filing-v1".into(), quality_ranks: BTreeMap::from([("qualified-filing-en-v1".into(),1)]),
    minimum_score_by_profile: BTreeMap::from([("qualified-filing-en-v1".into(),0.85)]) } }
struct ScriptedScorer;
impl LatticeScorer for ScriptedScorer {
    fn package_id(&self)->&str {"shared-classifier-package"}
    fn provider_recipe_id(&self)->&str {"filing-recipe-v1"}
    fn policy_profile_id(&self)->&str {"qualified-filing-en-v1"}
    fn supported_languages(&self)->BTreeSet<String> {BTreeSet::from(["en".into()])}
    fn label_limit(&self)->usize {14}
    fn input_limit(&self)->usize {4096}
    fn score(&self,request:&LatticeScoreRequest)->Result<LatticeScoreResult,String> {
        Ok(LatticeScoreResult::validate(request,self.package_id(),self.provider_recipe_id(),
            self.policy_profile_id(),vec![
                LatticeScore::new("600",0.91,LatticeScoreKind::Sigmoid),
                LatticeScore::new("500",0.12,LatticeScoreKind::Sigmoid)],
            request.catalog.labels.iter().map(|label|label.label_id.clone()).collect(),false))
    }
}
fn capture(f:&mut Fixture)->String {
    f.coordinator.capture(&f.handle,CaptureFrame::new("A circuit analysis note.",
        CaptureChannel::Typed,"p10-review",LatticeAnchor::udc("500"),"p10-human","test-v1"),NOW)
        .unwrap().id
}
#[test]
// slow: capture writes the circuit source SSC facts through enrichment_stage::facts and eidetic_lib::lookup, and may wait for the once-per-process FDC load started in the background at estate open (first_capture_warmup.rs).
fn review_does_not_mutate_and_apply_audits_exact_actor() {
    let mut f=fixture();let id=capture(&mut f);let scorer=ScriptedScorer;
    let report=f.coordinator.run_lattice_score_batch(&f.handle,&scorer,&catalog(),&policy(),32,NOW).unwrap();
    assert_eq!(report.scored,1,"batch must score the captured item (an empty report means the drain lease was held elsewhere)");
    let suggestion=f.coordinator.review_lattice_scores(&f.handle,&[id.clone()],&catalog(),&policy())
        .unwrap().into_iter().next().expect("accepted filing suggestion");
    assert_eq!(suggestion.suggested_code,"600");
    assert_eq!(f.store.get_drawer(&id).unwrap().unwrap().udc_code,"500");
    let applied=f.coordinator.apply_lattice_scores(&f.handle,&[LatticeApplyRequest {
        result_id:suggestion.result_id.clone(),source_id:id.clone(),
        expected_source_revision_digest:suggestion.source_revision_digest.clone() }],
        &catalog(),&policy(),"reviewer@example.test",NOW).unwrap();
    assert_eq!(applied[0].disposition,LatticeApplyDisposition::Applied);
    assert_eq!(f.store.get_drawer(&id).unwrap().unwrap().udc_code,"600");
    assert!(f.coordinator.review_lattice_scores(&f.handle,&[id.clone()],&catalog(),&policy()).unwrap().is_empty());
    let trail=f.coordinator.estate_for(&f.handle).unwrap().audit_trail(&id).unwrap();
    assert!(trail.iter().any(|event| event.actor=="reviewer@example.test"
        && event.reason.as_ref().is_some_and(|reason|reason.contains(&suggestion.result_id))));
}
#[test]
fn source_edit_and_profile_switch_refuse_stale_apply() {
    let mut f=fixture();let id=capture(&mut f);let scorer=ScriptedScorer;
    let report=f.coordinator.run_lattice_score_batch(&f.handle,&scorer,&catalog(),&policy(),32,NOW).unwrap();
    assert_eq!(report.scored,1,"batch must score the captured item (an empty report means the drain lease was held elsewhere)");
    let suggestion=f.coordinator.review_lattice_scores(&f.handle,&[id.clone()],&catalog(),&policy())
        .unwrap().into_iter().next().unwrap();
    f.coordinator.reanchor_anchor_at(&f.handle,&id,LatticeAnchor::udc("700"),"human","manual correction",NOW).unwrap();
    let applied=f.coordinator.apply_lattice_scores(&f.handle,&[LatticeApplyRequest {
        result_id:suggestion.result_id,source_id:id.clone(),
        expected_source_revision_digest:suggestion.source_revision_digest }],
        &catalog(),&policy(),"reviewer@example.test",NOW).unwrap();
    assert_eq!(applied[0].disposition,LatticeApplyDisposition::Stale);
    assert_eq!(f.store.get_drawer(&id).unwrap().unwrap().udc_code,"700");
    let strict=LatticeScorePolicy { policy_revision:"filing-v2".into(),
        minimum_score_by_profile:BTreeMap::from([("qualified-filing-en-v1".into(),0.95)]), ..policy() };
    assert!(f.coordinator.review_lattice_scores(&f.handle,&[id],&catalog(),&strict).unwrap().is_empty());
}
