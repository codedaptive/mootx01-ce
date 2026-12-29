//! Fixtures and helpers shared by more than one coordinator test topic.
use super::*;

/// The coordinator suite's one instant, epoch milliseconds (2023-11-14T22:13:20Z).
pub(super) const NOW: i64 = 1_700_000_000_000;

pub(super) fn open_one() -> (EstateCoordinator, EstateHandle) {
    let mut coord = EstateCoordinator::new();
    // InMemoryDrawerStore::new allocates InMemoryStorage internally.
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let handle = coord
        .open_with_federation(store, OwnerCredentials::new("owner"), 0, 100, true)
        .expect("open");
    (coord, handle)
}

pub(super) fn cap_frame(content: &str) -> CaptureFrame {
    CaptureFrame::new(
        content,
        CaptureChannel::Typed,
        "study",
        LatticeAnchor::udc("0"),
        "alice",
        "test-v1",
    )
}

pub(super) fn tunnel_frame(
    source: &str,
    target: &str,
    label: &str,
) -> locus_kit::frames::TunnelCaptureFrame {
    locus_kit::frames::TunnelCaptureFrame::new(source, "r1", target, "r2", label, "bilby")
}

/// Create a fresh in-memory DrawerStore and its backing Storage for provision tests.
///
/// Returns `(new_database, store, storage)` where `new_database` is the
/// classifier's token, taken before the store opens on the storage (S-234 R-3),
/// `store` is an `Arc<dyn DrawerStore>` for the LocusKit estate and `storage`
/// is an `Arc<dyn Storage>` (the same `InMemoryStorage`) for Corpus +
/// VectorStore construction.  The shared `InMemoryStorage` means one
/// SQLite-equivalent in-memory instance backs all three sub-stores.
pub(super) fn make_provision_stores() -> (
    crate::estate_database_classifier::NewEstateDatabase,
    Arc<dyn DrawerStore>,
    Arc<dyn Storage>,
) {
    use persistence_kit::inmemory::InMemoryStorage;
    use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
    let storage = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    let new_database = new_database_token(storage.as_ref());
    let store = Arc::new(
        InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap()
    );
    (new_database, store as Arc<dyn DrawerStore>, storage as Arc<dyn Storage>)
}

/// The classifier's token for a storage no store has opened yet.
pub(super) fn new_database_token(storage: &dyn Storage) -> crate::estate_database_classifier::NewEstateDatabase {
    use crate::estate_database_classifier::{classify, EstateDatabaseState};
    match classify(storage) {
        Ok(EstateDatabaseState::New(token)) => token,
        other => panic!("a never-opened storage is new, got {other:?}"),
    }
}

pub(super) fn glk_params(name: &str) -> EstateProvisionParams {
    EstateProvisionParams {
        estate_name: name.to_string(),
        kind: EstateKind::Glk,
        zoom_window_low: 1,
        zoom_window_high: 10,
        framework_profile: "KnowledgeWork".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    }
}

pub(super) fn locus_only_params(name: &str) -> EstateProvisionParams {
    EstateProvisionParams {
        estate_name: name.to_string(),
        kind: EstateKind::LocusOnly,
        zoom_window_low: 0,
        zoom_window_high: 5,
        framework_profile: "MinimalProfile".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    }
}

pub(super) fn open_one_with_vectors() -> (EstateCoordinator, EstateHandle, Arc<VectorStore>) {
    let (mut coord, h) = open_one();
    let storage: Arc<dyn persistence_kit::Storage> =
        Arc::new(persistence_kit::inmemory::InMemoryStorage::with_estate(
            uuid::Uuid::new_v4(),
        ));
    storage
        .open(&VectorStore::schema_declaration())
        .expect("open vector schema");
    let vs = Arc::new(VectorStore::new(storage, None));
    coord.register_vector_store(&h, vs.clone());
    (coord, h, vs)
}

pub(super) fn hunt_near() -> engram_lib::Engram {
    substrate_types::fingerprint256::Fingerprint256::new(0xAAAA, 0xBBBB, 0xCCCC, 0xDDDD)
}

pub(super) fn hunt_plant(
    coord: &EstateCoordinator,
    h: &EstateHandle,
    vs: &VectorStore,
    content: &str,
    engram: &engram_lib::Engram,
) -> locus_kit::drawer::Drawer {
    let drawer = coord.capture(h, cap_frame(content), NOW).expect("capture");
    vs.add_vector(&drawer.id, engram, "minilm-v6", "1.0", NOW)
        .expect("add_vector");
    drawer
}

/// The caller's write instant (2024-03-05T06:07:08.123Z), later than
/// every fixture capture at `NOW`.
pub(super) const CALLER_NOW: i64 = 1_709_618_828_123;

pub(super) struct WindowExtractor(pub(super) fact_extraction_kit::FactExtractorModelSpec);
impl fact_extraction_kit::FactExtractor for WindowExtractor {
    fn spec(&self) -> &fact_extraction_kit::FactExtractorModelSpec { &self.0 }
    fn extract(&self, _: &fact_extraction_kit::FactExtractionRequest)
        -> Result<fact_extraction_kit::FactExtractionResponse, fact_extraction_kit::FactExtractionError> {
        Err(fact_extraction_kit::FactExtractionError::Unavailable("fixture".into()))
    }
}

pub(super) struct WindowScorer;
impl lattice_lib::lattice_scoring::LatticeScorer for WindowScorer {
    fn package_id(&self) -> &str { "fixture" }
    fn provider_recipe_id(&self) -> &str { "recipe" }
    fn policy_profile_id(&self) -> &str { "quality" }
    fn supported_languages(&self) -> std::collections::BTreeSet<String> { ["en".into()].into() }
    fn label_limit(&self) -> usize { 14 }
    fn input_limit(&self) -> usize { 4096 }
    fn score(&self, _: &lattice_lib::lattice_scoring::LatticeScoreRequest)
        -> Result<lattice_lib::lattice_scoring::LatticeScoreResult, String> { Err("fixture".into()) }
}

pub(super) struct RegisteredSpanEncoder(pub(super) corpus_kit::encoder::EncoderModelSpec);

impl corpus_kit::encoder::SpanEncoder for RegisteredSpanEncoder {
    fn spec(&self) -> &corpus_kit::encoder::EncoderModelSpec { &self.0 }
    fn encode_query(&self, _text: &str) -> Result<Vec<f32>, corpus_kit::encoder::EncoderError> {
        Ok(Vec::new())
    }
    fn encode_spans(&self, spans: &[&str]) -> Result<Vec<Vec<f32>>, corpus_kit::encoder::EncoderError> {
        Ok(spans.iter().map(|_| Vec::new()).collect())
    }
}
