// Shared setup for anomaly_sweep_duty_parity: the fixed clock, the cohort
// room and its content, the outlier, the provisioned estate and the capture
// helper.

use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
use genius_locus_kit::handle::EstateHandle;
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

pub(super) const NOW: i64 = 1_750_000_000_000;
pub(super) const WING: &str = "Agentic Memory";
pub(super) const ROOM: &str = "test-cohort";

pub(super) const COHORT: [&str; 5] = [
    "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
    "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout list.",
    "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon deployment checklist.",
    "Project Falcon deadline was moved to March. Falcon deploy target is the staging cluster. Maria owns the Falcon rollout checklist.",
    "Project Falcon deadline moved to March. Falcon deploy target is the staging cluster. Maria controls the Falcon rollout checklist.",
];
pub(super) const OUTLIER: &str =
    "Banana pudding recipe: vanilla wafers layered with custard and sliced bananas. Refrigerate overnight before serving.";

pub(super) fn provision() -> (EstateCoordinator, EstateHandle) {
    let (coord, handle, _) = provision_with_storage();
    (coord, handle)
}

/// `provision`, also returning the estate's storage for a raw row rewrite.
pub(super) fn provision_with_storage() -> (EstateCoordinator, EstateHandle, Arc<dyn Storage>) {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = crate::new_database::new_database(storage.as_ref());
    let store: Arc<dyn DrawerStore> =
        Arc::new(InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap());
    let storage_dyn: Arc<dyn Storage> = storage;
    let raw = Arc::clone(&storage_dyn);
    let mut coord = EstateCoordinator::new();
    let params = EstateProvisionParams {
        estate_name: "Anomaly Duty Test Estate".to_string(),
        kind: EstateKind::Glk,
        zoom_window_low: 1,
        zoom_window_high: 10,
        framework_profile: "KnowledgeWork".to_string(),
        sync_mode: SyncMode::None,
        lifetime: EstateLifetime::Durable,
    };
    let handle = coord
        .provision(new_database, store, storage_dyn, None, OwnerCredentials::new("anomaly-duty"), params,
            vec![EmbeddingModelConfig::Deterministic])
        .expect("provision");
    (coord, handle, raw)
}

pub(super) fn capture(coord: &EstateCoordinator, handle: &EstateHandle, content: &str) -> String {
    let frame = CaptureFrame::new(content, CaptureChannel::Typed, ROOM, LatticeAnchor::udc("000"),
        "anomaly-duty", "test-embed-v1");
    // Anomaly scoring consumes the source fingerprints and audit trail, not SSC facts.
    coord.estate_for(handle).unwrap().capture(frame, NOW).expect("capture").id
}
