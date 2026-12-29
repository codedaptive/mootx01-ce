//! Shared clock, cluster bodies, estate and sweep helpers for the
//! sensitivity-inheritance consolidation tests.

use std::sync::Arc;

use genius_locus_kit::brain::consolidation_cycle::ConsolidationConfig;
use genius_locus_kit::EstateCoordinator;
use locus_kit::adjectives::AdjectiveSensitivity;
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

// Near-identical bodies that cluster together under the deterministic fingerprint model.
pub(super) const CLUSTER_BODIES: [&str; 4] = [
    "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
    "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist now.",
    "Project Falcon deadline moved to March again. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
    "Project Falcon deadline moved to March. Falcon deploy target remains the staging cluster. Maria owns the Falcon rollout checklist.",
];

pub(super) fn open_one() -> (EstateCoordinator, genius_locus_kit::EstateHandle) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(storage, NOW, None).unwrap());
    let mut coord = EstateCoordinator::new();
    let handle = coord
        .open(store, OwnerCredentials::new("sens-consolidation-tests"), 0, 100)
        .expect("open estate");
    let vs_storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let vector_store = Arc::new(VectorStore::open(vs_storage).expect("VectorStore::open"));
    coord.register_vector_store(&handle, vector_store);
    let corpus = attached_corpus(&coord, &handle, vec![EmbeddingModelConfig::Deterministic]);
    register_attached(&mut coord, &handle, corpus);
    (coord, handle)
}

/// Capture a drawer with a given body and adjective sensitivity tier.
pub(super) fn capture_with_sensitivity(
    coord: &EstateCoordinator,
    handle: &genius_locus_kit::EstateHandle,
    body: &str,
    sensitivity: AdjectiveSensitivity,
    at: i64,
) -> String {
    let mut frame = CaptureFrame::new(
        body,
        CaptureChannel::Typed,
        "inbox",
        LatticeAnchor::udc("000"),
        "sens-test",
        "test-model-v1",
    );
    // CaptureFrame.sensitivity is the adjective sensitivity field (cookbook §2.3 bits 6–11).
    frame.sensitivity = sensitivity;
    coord.capture(handle, frame, at).expect("capture").id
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

/// Sweep: fingerprint then consolidate at 91 days out.
pub(super) fn sweep(
    coord: &EstateCoordinator,
    handle: &genius_locus_kit::EstateHandle,
    aged: i64,
    config: &ConsolidationConfig,
) -> usize {
    fingerprint_all(coord, handle, aged - DAY);
    coord
        .consolidation_sweep(handle, aged, config, None)
        .expect("consolidation sweep")
}
