use std::sync::{Arc, Mutex};
use locus_kit::drawer::Drawer;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate::Estate;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use locus_kit::source_mutation::{SourceMutationObserver, SourceMutationSession};
use persistence_kit::{RowStore, StorageRow};

#[derive(Default)]
pub struct Times {
    pub observed: Mutex<Vec<i64>>,
    pub finished: Mutex<Vec<i64>>,
}
struct Recorder(Arc<Times>);
struct Session(Arc<Times>);
impl SourceMutationObserver for Recorder {
    fn session(&self) -> Arc<dyn SourceMutationSession> { Arc::new(Session(self.0.clone())) }
}
impl SourceMutationSession for Session {
    fn observe(&self, _: Option<&StorageRow>, _: Option<&StorageRow>, _: &Arc<dyn RowStore>, now: i64) -> persistence_kit::error::StorageResult<()> {
        self.0.observed.lock().unwrap().push(now);
        Ok(())
    }
    fn finish(&self, _: &Arc<dyn RowStore>, now: i64) -> persistence_kit::error::StorageResult<()> {
        self.0.finished.lock().unwrap().push(now);
        Ok(())
    }
}

pub struct Fixture { pub estate: Estate, pub store: Arc<InMemoryDrawerStore>, pub drawer: Drawer }
impl Fixture {
    pub fn new() -> Self {
        let store = Arc::new(InMemoryDrawerStore::new(1_700_000_000_000, None).unwrap());
        let estate = Estate::create(store.clone(), OwnerCredentials::new("owner"), None).unwrap();
        let drawer = estate.capture(CaptureFrame::new("source content", CaptureChannel::Typed, "study", LatticeAnchor::udc("5"), "alice", "test-v1"), 1_700_000_001_000).unwrap();
        Self { estate, store, drawer }
    }
    pub fn record(&self) -> Arc<Times> {
        let log = Arc::new(Times::default());
        assert!(self.estate.install_source_mutation_observer(&self.store.storage().unwrap(), Arc::new(Recorder(log.clone()))));
        log
    }
    pub fn consolidation_drawers(&self) -> (Vec<Drawer>, Drawer, Drawer) {
        let drawers: Vec<Drawer> = (0..4).map(|i| self.estate.capture(
            CaptureFrame::new(format!("source {i}"), CaptureChannel::Typed, "study", LatticeAnchor::udc("5"), "alice", "test-v1"),
            1_700_000_001_000,
        ).unwrap()).collect();
        let lineage = uuid::Uuid::new_v4();
        let vague = |label: &str| {
            let mut d = Drawer::new(uuid::Uuid::new_v4().to_string(), label, &drawers[0].parent_node_id, "alice", 1_700_000_001_000, "test-v1");
            d.udc_code = "001".into();
            d.operational_bitmap = locus_kit::drawer_operational::DrawerFeatureFlags::IS_VAGUE;
            d.lineage_id = lineage;
            d
        };
        let first = vague("v1");
        let second = vague("v2");
        (drawers, first, second)
    }
    pub fn activate_recipe(&self) {
        let registry = locus_kit::fact_extractor_model_store::FactExtractorModelStore::new(self.store.storage().unwrap());
        registry.upsert(&crate::model_registry_rows::recipe_row("recipe", 0)).unwrap();
        registry.activate("recipe").unwrap();
    }
}

pub fn assert_now(log: &Times, name: &str) {
    let observed = log.observed.lock().unwrap();
    let finished = log.finished.lock().unwrap();
    assert!(!finished.is_empty(), "{name}: no finish");
    assert!(observed.iter().chain(finished.iter()).all(|&n| n == 4_102_444_800_000), "{name}: observe={observed:?} finish={finished:?}");
}
