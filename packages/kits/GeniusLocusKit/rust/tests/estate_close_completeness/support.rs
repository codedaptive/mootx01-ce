//! Shared setup of the estate-close tests: the clock, the subject producers,
//! the recall-score stubs, and the ways the tests admit an estate.

use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::{
    EstateCoordinator, EstateHandle, EstateKind, EstateLifetime, EstateProvisionParams, GraphCache,
    PreferenceStore, SubjectProducer, SubjectProducerError, SyncMode,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

pub(super) const NOW: i64 = 1_700_000_000;

/// Deterministic stub: derives a valid register subject from the content's
/// first line. Output text is a fixture, never a model claim.
pub(super) struct StubProducer;
impl SubjectProducer for StubProducer {
    fn pipeline_version(&self) -> &str {
        "close-completeness-stub-v1"
    }
    fn subject_for_content(&self, content: &str) -> Result<String, SubjectProducerError> {
        Ok(content.lines().next().unwrap_or("").chars().take(120).collect())
    }
}

/// A producer that answers `Unavailable`, so a sweep records the lane wait.
pub(super) struct UnavailableProducer;
impl SubjectProducer for UnavailableProducer {
    fn pipeline_version(&self) -> &str {
        "close-completeness-unavailable-v1"
    }
    fn subject_for_content(&self, _content: &str) -> Result<String, SubjectProducerError> {
        Err(SubjectProducerError::Unavailable("stub".to_string()))
    }
}

pub(super) struct StubGraphCache;
impl GraphCache for StubGraphCache {
    fn graph_score(&self, _drawer_id: &str) -> f32 {
        0.0
    }
}

pub(super) struct StubPreferenceStore;
impl PreferenceStore for StubPreferenceStore {
    fn preference_score(&self, _drawer_id: &str) -> f32 {
        0.0
    }
}

/// Open `store` into an EXISTING coordinator.
///
/// The coordinator must be the same instance across close and reopen: the
/// finding is that the stale registry entry lives on the coordinator, so a test
/// that mints a fresh `EstateCoordinator` for the second open throws the
/// evidence away and passes against pre-fix code. Reopening the same store into
/// the same coordinator is the reproduction.
pub(super) fn open_over(coord: &mut EstateCoordinator, store: Arc<dyn DrawerStore>) -> EstateHandle {
    coord
        .open(store, OwnerCredentials::new("close-completeness"), 0, 100)
        .expect("open must succeed")
}

pub(super) fn seed_debt(coord: &EstateCoordinator, handle: &EstateHandle, count: usize) {
    for i in 1..=count {
        coord.capture(handle, debt_frame(i), NOW).expect("capture must succeed");
    }
}

/// A row that owes a subject.
pub(super) fn debt_frame(i: usize) -> CaptureFrame {
    CaptureFrame::new(
        format!("Debt row number {i} awaiting a subject."),
        CaptureChannel::Typed,
        "close-completeness",
        LatticeAnchor::udc("000"),
        "close-completeness-tests",
        "test-model-v1",
    )
}

/// A frozen open of a never-provisioned estate on `coord`, with its encoder
/// lane logged off: it fills the frozen-handle set and the lane-off set,
/// which a writable provisioned estate leaves empty. A frozen open needs the
/// root node a first writable open writes, so the store is opened and closed
/// once before.
pub(super) fn open_frozen_unprovisioned(coord: &mut EstateCoordinator) -> EstateHandle {
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::new(NOW, None).unwrap());
    let seed = open_over(coord, Arc::clone(&store));
    coord.close(&seed).expect("close seed");
    let frozen = coord
        .open_with_policy(store, OwnerCredentials::new("close-completeness"), 0, 100, false, true)
        .expect("frozen open");
    // No `encoder_models` row is active on an estate never provisioned.
    coord.activate_span_encoder(&frozen, false);
    frozen
}

/// A provisioned GLK estate over in-memory storage: its Corpus, VectorStore
/// and corpus index state are registered.
pub(super) fn provision() -> (EstateCoordinator, EstateHandle) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = crate::new_database::new_database(storage.as_ref());
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap());
    let storage: Arc<dyn Storage> = storage;
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .provision(
            new_database,
            store,
            storage,
            None,
            OwnerCredentials::new("close-completeness"),
            EstateProvisionParams {
                estate_name: "Close Completeness".to_string(),
                kind: EstateKind::Glk,
                zoom_window_low: 0,
                zoom_window_high: 100,
                framework_profile: "Test".to_string(),
                sync_mode: SyncMode::None,
                lifetime: EstateLifetime::Durable,
            },
            vec![EmbeddingModelConfig::Deterministic],
        )
        .expect("provision");
    (coord, handle)
}
