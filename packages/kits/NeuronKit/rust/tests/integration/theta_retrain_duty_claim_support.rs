use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::{Duration, UNIX_EPOCH};

use genius_locus_kit::{brain::duty_queue::DutyKind, EstateCoordinator, EstateHandle};
use genius_locus_kit::recall::{GLKRecallMode, GLKRecallRequest, GLKRecallScoring, RecallFallbackPolicy, RecallOrigin};
use intellectus_lib::{StatSample, StatsSink};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_sqlite::SqliteDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::filter::{Filter, RecallFrame};
use neuron_kit::autonomic_governor::AutonomicGovernor;
use persistence_kit::{BackendConfiguration, SqliteStorage, Storage};
use queuekit::PersistenceKitBackend;

pub(super) const NOW: i64 = 1_700_000_000_000;
pub(super) const KIND: DutyKind = DutyKind::RetrainBasis;

pub(super) struct Metrics(
    pub(super) Mutex<Vec<String>>, pub(super) Arc<Mutex<EstateCoordinator>>, pub(super) EstateHandle,
);

impl StatsSink for Metrics {
    fn receive(&self, sample: StatSample) {
        if let StatSample::Metric { name, tags, .. } = sample {
            if name == "neuronkit.dream.auto_reindex" {
                // Prime after ALPHA's audit writes and before the retrain starts.
                assert_eq!(self.1.lock().unwrap().duty_debt_at(&self.2, KIND, NOW).unwrap(), 1);
            }
            let mut metrics = self.0.lock().unwrap();
            if let Some(error) = tags.get("error") { metrics.push(format!("error tag of {name}: {error}")); }
            metrics.push(name);
        }
    }
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        let path = std::env::temp_dir().join(format!("theta-duty-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

pub(super) struct Estate {
    pub(super) coord: Arc<Mutex<EstateCoordinator>>,
    pub(super) handle: EstateHandle,
    storage: Arc<dyn Storage>,
    scratch: Scratch,
}

impl Estate {
    pub(super) fn new() -> Self {
        Self::with_drawers(8)
    }

    pub(super) fn with_drawers(count: usize) -> Self {
        Self::with_models(count, corpus_kit_providers::default_ensemble(), |storage| storage)
    }

    pub(super) fn deterministic(count: usize) -> Self {
        Self::with_models(count, vec![corpus_kit::EmbeddingModelConfig::Deterministic], |storage| storage)
    }

    pub(super) fn with_models(count: usize, models: Vec<corpus_kit::EmbeddingModelConfig>,
        corpus_storage: impl FnOnce(Arc<dyn Storage>) -> Arc<dyn Storage>) -> Self {
        let scratch = Scratch::new();
        let path = scratch.0.join("estate.sqlite");
        let sqlite = SqliteDrawerStore::from_path(path.to_str().unwrap(), NOW / 1000, None, 5.0).unwrap();
        let storage = sqlite.storage().unwrap();
        let store: Arc<dyn DrawerStore> = Arc::new(sqlite);
        let mut coord = EstateCoordinator::new();
        let handle = coord.open(Arc::clone(&store), OwnerCredentials::new("theta-duty"), 0, 100).unwrap();
        let corpus = genius_locus_kit::test_support::attached_corpus(
            &coord, &handle, corpus_storage(coord.inventory_snapshot_storage(&handle).unwrap()),
            models,
        );
        let frames = (0..count).map(|i| CaptureFrame::new(
            &format!("harbour crossing ferry timetable document {i}"), CaptureChannel::Typed,
            "retrain", LatticeAnchor::udc("100"), "theta-duty", "test",
        )).collect();
        let drawers = coord.capture_batch(&handle, frames, NOW).unwrap();
        for drawer in drawers {
            assert!(corpus.index_content_structural(&drawer.id, NOW).unwrap());
        }
        coord.register_corpus(&handle, corpus).unwrap();
        Self { coord: Arc::new(Mutex::new(coord)), handle, storage, scratch }
    }

    pub(super) fn budget(&self, limited: bool) {
        self.coord.lock().unwrap().set_retraining_budget_override(
            limited.then(|| corpus_kit::RetrainingBudget::new(0, usize::MAX, None)),
        );
    }

    pub(super) fn generation(&self) -> u64 {
        self.coord.lock().unwrap().recall_generation(&self.handle)
    }

    pub(super) fn queue(&self) -> (PersistenceKitBackend, PathBuf) {
        let config = self.storage.configuration().queue_sibling("queue.sqlite").unwrap();
        let path = match &config.backend {
            BackendConfiguration::Sqlite { path, .. } => PathBuf::from(path),
            _ => panic!("SQLite queue sibling expected"),
        };
        let storage: Arc<dyn Storage> = Arc::new(SqliteStorage::new(config).unwrap());
        (PersistenceKitBackend::new(storage), path)
    }

    pub(super) fn grow_and_recall(&self) {
        let mut coord = self.coord.lock().unwrap();
        let corpus = coord.corpus_for(&self.handle).unwrap();
        let words = "almond bicycle canyon dolphin emerald forest glacier horizon ivory jasmine \
            kettle lantern meadow nebula orchard penguin quartz rainbow sapphire thunder \
            umbrella volcano walnut xylophone yellow zephyr anchor blossom crystal desert \
            eclipse feather garden harvest island journey kingdom lemon mountain nickel \
            ocean prairie river sunset temple universe valley whisper";
        let frames = (0..30).map(|i| CaptureFrame::new(
            &format!("{words} {i}"), CaptureChannel::Typed, "retrain",
            LatticeAnchor::udc("100"), "theta-duty", "test",
        )).collect();
        for drawer in coord.capture_batch(&self.handle, frames, NOW + 60_000).unwrap() {
            assert!(corpus.index_content(&drawer.id, NOW + 60_000).unwrap());
        }
        let request = GLKRecallRequest::new(
            RecallFrame::new(vec![Filter::Unconfirmed]), GLKRecallMode::LocusOnly,
            GLKRecallScoring::Raw, 50, RecallFallbackPolicy::FailClosed, RecallOrigin::External,
        );
        coord.recall_scored(&self.handle, request, NOW + 60_000).unwrap();
        assert!(coord.dreaming_queue_pending_count_for_gate(&self.handle).unwrap_or(0) > 0);
    }

    pub(super) fn governor(&self) -> AutonomicGovernor {
        AutonomicGovernor::new_for_testing_with_pool(
            Arc::clone(&self.coord), self.handle.clone(),
            u64::MAX, None, u64::MAX, self.scratch.0.join("pool"), self.scratch.0.join("table"),
        ).with_clock(Arc::new(|| UNIX_EPOCH + Duration::from_secs(1_700_000_000)))
    }
}
