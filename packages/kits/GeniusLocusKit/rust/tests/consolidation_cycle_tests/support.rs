// Shared setup for the consolidation-cycle tests: the fixture clock, the
// Falcon cluster and distinct bodies, the estate opener, capture,
// fingerprinting and the swept fixture estate.

use std::sync::Arc;

use genius_locus_kit::brain::consolidation_cycle::ConsolidationConfig;
use genius_locus_kit::EstateCoordinator;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use corpus_kit::EmbeddingModelConfig;
use crate::attached_corpus::{attached_corpus, register_attached};
use persistence_kit::inmemory::InMemoryStorage;
use uuid::Uuid;
use synapsekit::vector_store::VectorStore;

// Fixture clock is epoch milliseconds; offsets are milliseconds.
pub(super) const NOW: i64 = 1_700_000_000_000;
pub(super) const DAY: i64 = 86_400_000;

pub(super) const CLUSTER_BODIES: [&str; 4] = [
    "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
    "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist now.",
    "Project Falcon deadline moved to March again. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
    "Project Falcon deadline moved to March. Falcon deploy target remains the staging cluster. Maria owns the Falcon rollout checklist.",
];
pub(super) const DISTINCT_BODIES: [&str; 2] = [
    "Grandmother's lasagna recipe uses fresh basil. The oven runs hot at 400 degrees. Sunday dinners start at six.",
    "The telescope needs a new focuser knob. Jupiter rises after midnight this week. Collimation drifts in cold air.",
];

pub(super) fn open_one() -> (EstateCoordinator, genius_locus_kit::EstateHandle) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(storage, NOW, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(store, OwnerCredentials::new("owner-consolidation-tests"), 0, 100)
        .expect("open estate");
    let vs_storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let vector_store = Arc::new(VectorStore::open(vs_storage).expect("VectorStore::open"));
    coord.register_vector_store(&handle, vector_store);
    // Corpus registration: the defrag path expunges the vague item, and the
    // cross-kit vector delete needs the corpus model id (production shape).
    let corpus = attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Deterministic]);
    register_attached(&mut coord, &handle, corpus);
    (coord, handle)
}

pub(super) fn capture_at(
    coord: &EstateCoordinator,
    handle: &genius_locus_kit::EstateHandle,
    body: &str,
    at: i64,
) -> String {
    let frame = CaptureFrame::new(
        body,
        CaptureChannel::Typed,
        "inbox",
        LatticeAnchor::udc("000"),
        "test-consolidation",
        "test-model-v1",
    );
    // Consolidation reads source bodies and the fingerprint lane populated below,
    // not the coordinator capture's SSC enrichment.
    coord.estate_for(handle).expect("estate").capture(frame, at).expect("capture").id
}


/// Write the structural fingerprint lane entry for every active drawer —
/// the encode rider's per-drawer work, applied estate-wide so tests that
/// capture without draining a corpus queue reach the same populated lane.
pub(super) fn fingerprint_all(coord: &EstateCoordinator, handle: &genius_locus_kit::EstateHandle, now: i64) {
    let estate = coord.estate_for(handle).expect("estate");
    for d in estate.all_drawers().expect("all_drawers") {
        if !d.content.is_empty() {
            coord
                .write_structural_fingerprint(handle, &d.id, &d.content, now)
                .expect("write_structural_fingerprint");
        }
    }
}

/// Capture the fixture corpus, fingerprint it, sweep 91 days later.
pub(super) fn consolidated_estate() -> (
    EstateCoordinator,
    genius_locus_kit::EstateHandle,
    Vec<String>,
    i64,
    usize,
) {
    consolidated_estate_with(&CLUSTER_BODIES, &ConsolidationConfig::default())
}

pub(super) fn consolidated_estate_with(bodies: &[&str], config: &ConsolidationConfig) -> (
    EstateCoordinator,
    genius_locus_kit::EstateHandle,
    Vec<String>,
    i64,
    usize,
) {
    let (coord, handle) = open_one();
    let mut cluster_ids = Vec::new();
    for (i, body) in bodies.iter().enumerate() {
        cluster_ids.push(capture_at(&coord, &handle, body, NOW + i as i64 * 1000));
    }
    for (i, body) in DISTINCT_BODIES.iter().enumerate() {
        let _ = capture_at(&coord, &handle, body, NOW + (100 + i as i64) * 1000);
    }
    fingerprint_all(&coord, &handle, NOW);
    let aged = NOW + 91 * DAY;
    let produced = coord
        .consolidation_sweep(&handle, aged, config, None)
        .expect("consolidation sweep");
    (coord, handle, cluster_ids, aged, produced)
}
