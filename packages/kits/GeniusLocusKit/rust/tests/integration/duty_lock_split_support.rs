use std::collections::{BTreeMap, BTreeSet};
use std::sync::{atomic::{AtomicUsize, Ordering}, mpsc, Arc, Mutex};
use std::thread;
use genius_locus_kit::{brain::duty_queue::{set_duty_step_probe, DutyClaim, DutyDrainReport, DutyKind},
    lattice_scoring::LatticeScorerActivation, lattice_suggestion_adapter::LatticeScorePolicy, EstateCoordinator, EstateHandle};
use lattice_lib::lattice_scoring::{LatticeLabel, LatticeLabelCatalog, LatticeScore, LatticeScoreKind,
    LatticeScoreRequest, LatticeScoreResult, LatticeScorer};
use locus_kit::{drawer_operational::CaptureChannel, drawer_store::DrawerStore,
    drawer_store_inmemory::InMemoryDrawerStore, estate_types::{LatticeAnchor, OwnerCredentials}, frames::CaptureFrame};
use super::span_encoder_lane_support::NOW;

const MODEL_ROOM: [&str; 3] = [
    "Sanjay loves painting in Brazil and runs marathons in Rio.",
    "Priya reviewed the Geneva contract with Sarah.",
    "Maria manages the Falcon deployment in London.",
];

pub(super) fn model_phase_fixture() -> (EstateCoordinator, EstateHandle, Vec<(String, String)>) {
    model_phase_rooms_fixture(&[("model-room", MODEL_ROOM)])
}

pub(super) fn model_phase_rooms_fixture(rooms: &[(&str, [&str; 3])]) -> (EstateCoordinator, EstateHandle, Vec<(String, String)>) {
    let mut coord = EstateCoordinator::new();
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord.open(store, OwnerCredentials::new("model-phase"), 0, 100).unwrap();
    let corpus = crate::attached_corpus::attached_corpus(&coord, &handle, vec![corpus_kit::EmbeddingModelConfig::Deterministic]);
    coord.inventory_snapshot_storage(&handle).unwrap()
        .migrate(&corpus_kit_providers::wing_lexicon_store::WingLexiconStore::payload_schema_declaration()).unwrap();
    let mut drawers = Vec::new();
    for &(room, contents) in rooms {
        for content in contents {
            let mut frame = CaptureFrame::new(content, CaptureChannel::Typed, room, LatticeAnchor::udc("000"), "model-phase", "deterministic");
            frame.wing = Some("Engineering".into());
            let drawer = coord.capture(&handle, frame, NOW).unwrap();
            assert!(corpus.index_content(&drawer.id, NOW).unwrap());
            let facts = coord.estate_for(&handle).unwrap().drawer_by_id(&drawer.id).unwrap().unwrap().ssc_facts.unwrap();
            drawers.push((drawer.id, facts));
        }
    }
    crate::attached_corpus::register_attached(&mut coord, &handle, corpus);
    (coord, handle, drawers)
}

pub(super) fn settle_census_audit_cursor(coord: &EstateCoordinator, handle: &EstateHandle) {
    for _ in 0..2 {
        coord.duty_debt_at(handle, DutyKind::ChestRebin, NOW).unwrap();
    }
}

pub(super) fn run_model_phase_unlocked(coord: EstateCoordinator, handle: &EstateHandle, kind: DutyKind)
    -> (Arc<Mutex<EstateCoordinator>>, DutyDrainReport, bool, bool) {
    assert!(coord.enqueue_duty(handle, kind, NOW).unwrap());
    let gate = coord.foreground_gate();
    let host = Arc::new(Mutex::new(coord));
    let worker_host = Arc::clone(&host);
    let worker_handle = handle.clone();
    let (entered_tx, entered_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let worker = thread::spawn(move || {
        let work = match worker_host.lock().unwrap().claim_duty(&worker_handle, kind, NOW).unwrap() {
            DutyClaim::Work(work) => work,
            DutyClaim::Settled(_) => panic!("expected claimed work"),
        };
        let first = std::cell::Cell::new(true);
        set_duty_step_probe(Some(Box::new(move || {
            if first.replace(false) {
                entered_tx.send(()).unwrap();
                release_rx.recv().unwrap();
            }
        })));
        let output = work.run(&gate);
        set_duty_step_probe(None);
        worker_host.lock().unwrap().commit_duty(&worker_handle, output, NOW).unwrap()
    });
    entered_rx.recv().unwrap();
    let (available, recalled) = match host.try_lock() {
        Ok(guard) => (true, guard.recall_kg_facts(handle).is_ok()),
        Err(_) => (false, false),
    };
    release_tx.send(()).unwrap();
    let report = worker.join().unwrap();
    (host, report, available, recalled)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum SecondCallMode { Ok, Fail, Mismatch }

pub(super) struct Scorer { pub(super) calls: Arc<AtomicUsize>, pub(super) mode: SecondCallMode, pub(super) old: bool }

impl LatticeScorer for Scorer {
    fn package_id(&self) -> &str { "duty-phase-classifier" }
    fn provider_recipe_id(&self) -> &str { if self.old { "duty-phase-old" } else { "duty-phase-recipe" } }
    fn policy_profile_id(&self) -> &str { if self.old { "old" } else { "test" } }
    fn supported_languages(&self) -> BTreeSet<String> { BTreeSet::from(["en".into()]) }
    fn label_limit(&self) -> usize { 14 }
    fn input_limit(&self) -> usize { 4096 }
    fn score(&self, request: &LatticeScoreRequest) -> Result<LatticeScoreResult, String> {
        let call = self.calls.fetch_add(1, Ordering::SeqCst);
        if self.mode == SecondCallMode::Fail && call == 1 { return Err("scripted failure".into()); }
        let score = if !self.old && self.mode == SecondCallMode::Ok && request.text.contains("negative") { 0.12 } else { 0.91 };
        let recipe = if self.mode == SecondCallMode::Mismatch && call == 1 { "mismatched-recipe" } else { self.provider_recipe_id() };
        Ok(LatticeScoreResult::validate(request, self.package_id(), recipe,
            self.policy_profile_id(), vec![LatticeScore::new("600", score, LatticeScoreKind::Sigmoid)],
            request.catalog.labels.iter().map(|label| label.label_id.clone()).collect(), false))
    }
}

pub(super) fn lattice_catalog_policy() -> (LatticeLabelCatalog, LatticeScorePolicy) {
    let catalog = LatticeLabelCatalog::new("duty-phase-catalog", &"a".repeat(64), "en", 1,
        vec![LatticeLabel::new("600", "fdc:600", "Technology", vec!["000".into(), "600".into()])]);
    let policy = LatticeScorePolicy { catalog_id: catalog.catalog_id.clone(), policy_revision: "v1".into(),
        quality_ranks: BTreeMap::from([("old".into(), 0), ("test".into(), 1)]),
        minimum_score_by_profile: BTreeMap::from([("old".into(), 0.85), ("test".into(), 0.85)]) };
    (catalog, policy)
}

pub(super) fn lattice_fixture(mode: SecondCallMode) -> (EstateCoordinator, EstateHandle, Arc<InMemoryDrawerStore>, Vec<String>, Arc<AtomicUsize>) {
    let (mut coord, handle, store) = super::fact_extraction_off_support::estate();
    let ids = ["positive circuit analysis", "negative circuit analysis"].into_iter().map(|text| {
        coord.capture(&handle, CaptureFrame::new(text, CaptureChannel::Typed, "lattice-duty",
            LatticeAnchor::udc("500"), "test", "test-v1"), NOW).unwrap().id
    }).collect();
    let (catalog, policy) = lattice_catalog_policy();
    let calls = Arc::new(AtomicUsize::new(0));
    coord.activate_lattice_scorer(&handle, LatticeScorerActivation {
        scorer: Arc::new(Scorer { calls: Arc::clone(&calls), mode, old: false }), catalog, policy,
    }).unwrap();
    (coord, handle, store, ids, calls)
}

