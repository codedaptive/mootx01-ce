// codechi:test rit
//! The incremental duty census (brain/duty_census.rs), twin of Swift
//! DutyCensusTests: a count is taken once and answered from the cache until
//! a write that can change it lands; a structural write (a capture) dirties
//! every duty, a flag-only write (a subject line) dirties only the duty it
//! feeds, and a duty's own batch dirties that duty.

use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::brain::duty_census::duties_touched_by;
use genius_locus_kit::brain::duty_queue::DutyKind;
use genius_locus_kit::coordinator::{EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
use genius_locus_kit::handle::EstateHandle;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use std::collections::HashSet;
use uuid::Uuid;

const ROOM: &str = "duty-census";

fn provision() -> (EstateCoordinator, EstateHandle) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = crate::new_database::new_database(storage.as_ref());
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&storage), 1_750_000_000_000, None).unwrap());
    let storage_dyn: Arc<dyn Storage> = storage;
    let mut coord = EstateCoordinator::new();
    let params = EstateProvisionParams {
        estate_name: "Duty Census Test Estate".to_string(),
        kind: EstateKind::Glk,
        zoom_window_low: 1,
        zoom_window_high: 10,
        framework_profile: "KnowledgeWork".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    };
    let handle = coord
        .provision(new_database, store, storage_dyn, None, OwnerCredentials::new("duty-census"), params,
            vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");
    (coord, handle)
}

fn frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(content, CaptureChannel::Typed, ROOM, LatticeAnchor::udc("000"), "duty-census-tests", "minilm-v6")
}

/// Rust verbs take a pre-narrowed `now`. This test folds a capture whose `now`
/// rounds into the first census millisecond via `epoch_millis_from_secs`.
/// The first census sets its cursor to `HLC { now_millis - 1, MAX, MAX }`
/// in `brain/duty_census/estate_coordinator_debt.rs` `fold_duty_census`. With these timestamps,
/// truncation can seed an audit HLC at or before the cursor, so it is skipped
/// unless the store clock has already advanced beyond it. No Swift twin
/// (S-374): Swift verbs take `Date` and narrow inside with `EpochMillis.from`.
#[test]
fn a_capture_rounded_into_the_census_millisecond_is_counted() {
    let (coord, handle) = provision();
    let t = 2_000_000_000.123_6_f64;
    let t_later = 2_000_000_000.123_9_f64;
    let census_ms = substrate_types::epoch_millis::epoch_millis_from_secs(t);
    assert_eq!(census_ms, 2_000_000_000_124);
    let capture_ms = substrate_types::epoch_millis::epoch_millis_from_secs(t_later);
    assert_eq!(capture_ms, census_ms);

    assert!(!coord.enqueue_duty(&handle, DutyKind::ChestRebin, census_ms).unwrap());
    let census = coord.duty_census(&handle).expect("census");
    assert!(!census.dirty.contains(&DutyKind::ChestRebin));
    let cursor = census.cursor.unwrap();
    assert_eq!(cursor.physical_time, census_ms - 1);
    assert_eq!(cursor.logical_count, i32::MAX);
    assert_eq!(cursor.node_id, i32::MAX);

    coord.capture(&handle, frame("rounded capture"), capture_ms).expect("capture");
    let _ = coord.enqueue_duty(&handle, DutyKind::AnomalySweep, census_ms + 1).unwrap();
    let census = coord.duty_census(&handle).expect("census");
    assert!(census.dirty.contains(&DutyKind::ChestRebin), "the capture dirties the clean chest rebin census");
    assert_eq!(census.cursor.unwrap().physical_time, capture_ms);
}

#[test]
// slow: 500 captures cross the shipping chest-capacity boundary so cached and dirty census states include rebin debt.
fn census_folds_verbs_and_batches() {
    let (mut coord, handle) = provision();
    let estate = coord.estate_for(&handle).expect("estate").clone();
    let t0: i64 = substrate_types::epoch_millis::epoch_millis_from_secs(queuekit::wall_now_secs());

    // First census: a full count, then clean.
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::ChestRebin, t0).unwrap(), 0);
    let census = coord.duty_census(&handle).expect("census");
    assert!(!census.dirty.contains(&DutyKind::ChestRebin));
    assert_eq!(census.counts.get(&DutyKind::ChestRebin), Some(&0));

    // A capture is a structural write: every duty is dirty again and the
    // chest re-bin count is taken fresh.
    let frames: Vec<CaptureFrame> = (0..500)
        .map(|i| frame(&format!("Project Falcon status note {i}: the deploy target is the staging cluster.")))
        .collect();
    let drawers = coord.capture_batch(&handle, frames, t0 + 1_000).expect("batch");
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::ChestRebin, t0 + 1_000).unwrap(), 1);
    let census = coord.duty_census(&handle).expect("census");
    assert!(!census.dirty.contains(&DutyKind::ChestRebin));
    assert!(census.dirty.contains(&DutyKind::AnomalySweep), "the capture dirtied the other duties too");

    // Take the other count too (the provisioned estate's charter rooms owe
    // a first scoring) so the next fold shows only what the subject line
    // touches.
    let _ = coord.duty_debt_at(&handle, DutyKind::AnomalySweep, t0 + 1_000).unwrap();
    let census = coord.duty_census(&handle).expect("census");
    assert!(!census.dirty.contains(&DutyKind::ChestRebin) && !census.dirty.contains(&DutyKind::AnomalySweep));

    // A subject line is a flag-only write: the subject backfill is dirty,
    // the chest re-bin is not, and its count answers from the cache.
    estate.set_subject_representation(&drawers[0].id, "Falcon deploy target", "test-v1", t0 + 2_000).expect("subject");
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::ChestRebin, t0 + 2_000).unwrap(), 1);
    let census = coord.duty_census(&handle).expect("census");
    assert!(census.dirty.contains(&DutyKind::SubjectBackfill));
    assert!(!census.dirty.contains(&DutyKind::ChestRebin));

    assert_eq!(coord.run_chest_rebin_batch(&handle, 1, t0 + 4_000).unwrap(), 1);
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::ChestRebin, t0 + 4_000).unwrap(), 0);
}

#[test]
fn verb_classification() {
    let all: HashSet<DutyKind> = DutyKind::ALL.iter().copied().collect();
    assert_eq!(duties_touched_by("setSubject"), [DutyKind::SubjectBackfill].into_iter().collect());
    assert_eq!(duties_touched_by("subjectRefused"), [DutyKind::SubjectBackfill].into_iter().collect());
    assert!(duties_touched_by(locus_kit::drawer_store::ENCODE_COMPLETE_VERB).is_empty());
    assert!(duties_touched_by("reindexComplete").is_empty());
    assert_eq!(duties_touched_by("capture"), all);
    assert_eq!(duties_touched_by(locus_kit::estate_verbs::CHEST_REBIN_VERB), all);
}

/// An extractor that finds nothing, under recipe version `version`.
struct RecipeExtractor(fact_extraction_kit::FactExtractorModelSpec);
impl RecipeExtractor {
    fn new(version: &str) -> Self {
        Self(fact_extraction_kit::FactExtractorModelSpec {
            provider_id: "census".into(),
            model_id: "recipe".into(),
            model_version: version.into(),
            schema_version: "census-v1".into(),
            extractor_kind: fact_extraction_kit::FactExtractorKind::SpecializedModel,
            maximum_input_characters: 10_000,
            maximum_facts_per_source: 16,
        })
    }
}
impl fact_extraction_kit::FactExtractor for RecipeExtractor {
    fn spec(&self) -> &fact_extraction_kit::FactExtractorModelSpec { &self.0 }
    fn extract(&self, request: &fact_extraction_kit::FactExtractionRequest)
        -> Result<fact_extraction_kit::FactExtractionResponse, fact_extraction_kit::FactExtractionError> {
        Ok(fact_extraction_kit::FactExtractionResponse {
            source_digest: request.source_digest.clone(),
            provider_id: self.0.provider_id.clone(),
            model_id: self.0.model_id.clone(),
            model_version: self.0.model_version.clone(),
            schema_version: self.0.schema_version.clone(),
            candidates: Vec::new(),
        })
    }
}

/// Switching the fact extractor's recipe clears bit 28 on every source, a
/// write the audit log does not carry; the census must count the
/// fact-extraction debt fresh after it, or the duty never queues the
/// re-extraction. Swift twin: `DutyCensusTests`
/// "a fact extractor recipe switch dirties the fact-extraction census".
#[test]
fn a_fact_extractor_recipe_switch_dirties_the_fact_extraction_census() {
    use genius_locus_kit::derivations::DerivationStore;
    use locus_kit::{fact_derivation_binding::FactDerivationBindingStore, fact_enumeration::FactCanonicalValueStore};
    const NOW: i64 = 1_800_000_000_000;
    let mut coord = EstateCoordinator::new();
    let store = Arc::new(InMemoryDrawerStore::new(NOW, None).expect("store"));
    let handle = coord
        .open(Arc::clone(&store) as Arc<dyn DrawerStore>, OwnerCredentials::new("duty-census"), 0, 100)
        .expect("open estate");
    let storage = DrawerStore::storage(store.as_ref()).expect("storage");
    genius_locus_kit::hydration::open_estate_layout(storage.as_ref()).expect("estate layout");
    storage.open(&DerivationStore::schema_declaration()).expect("derivation schema");
    storage.open(&FactDerivationBindingStore::schema_declaration()).expect("binding schema");
    storage.open(&FactCanonicalValueStore::schema_declaration()).expect("canonical fact schema");
    coord.permit_fact_extraction_for_testing(&handle, NOW).expect("permit fact extraction");
    coord.capture(&handle, frame("Maya lives in Lisbon."), NOW).expect("capture");
    coord.activate_fact_extractor(Arc::new(RecipeExtractor::new("1")), "census-recipe", &handle).expect("activate");
    assert_eq!(coord.run_fact_extraction_batch(&handle, 16, NOW).expect("batch").completed_sources, 1);
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::FactExtraction, NOW).unwrap(), 0);
    let census = coord.duty_census(&handle).expect("census");
    assert!(!census.dirty.contains(&DutyKind::FactExtraction), "the settled count is cached");

    assert_eq!(coord.activate_fact_extractor(Arc::new(RecipeExtractor::new("2")), "census-recipe", &handle).expect("switch"), 1);
    let census = coord.duty_census(&handle).expect("census");
    assert!(census.dirty.contains(&DutyKind::FactExtraction));
    assert_eq!(coord.duty_debt_at(&handle, DutyKind::FactExtraction, NOW).unwrap(), 1);
    assert_eq!(coord.run_fact_extraction_batch(&handle, 16, NOW + 1_000).expect("batch").completed_sources, 1,
        "the switched recipe re-extracts the source");
}

/// `drain_statuses_at` ages the census lanes at the instant it is passed,
/// not the wall clock (SPEC I-8): a wing-lexicon reading stamped at `T` and
/// read at `T + 12_345` ms is 12 whole seconds old.
/// Swift twin: `DerivedSignalDrainLaneTests`.
#[test]
fn drain_statuses_at_ages_the_census_at_the_passed_instant() {
    use genius_locus_kit::coordinator::DrainStatus;
    const T: i64 = 1_709_620_000_000;
    let (coord, handle) = provision();
    coord.duty_debt_at(&handle, DutyKind::WingLexicon, T).expect("wing lexicon census");
    let statuses = coord.drain_statuses_at(&handle, T + 12_345).expect("drain statuses");
    let lexicon = statuses.iter().find(|s| s.name == DrainStatus::WING_LEXICON_NAME)
        .expect("a GLK estate with a Corpus reports the wing lexicon lane");
    assert_eq!(lexicon.detail.as_deref(), Some("signal: ppmi wing lexicon, census 12s ago"));
}
