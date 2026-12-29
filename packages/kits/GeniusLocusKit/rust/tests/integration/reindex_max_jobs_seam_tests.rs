use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{
    EstateCoordinator, EstateKind, EstateLifetime, EstateProvisionParams, SyncMode,
};
use locus_kit::drawer_operational::CaptureChannel;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::{LatticeAnchor, OwnerCredentials};
use locus_kit::frames::CaptureFrame;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::storage::Storage;
use uuid::Uuid;

const NOW: i64 = 1_700_000_000_000;

#[test]
fn reindex_max_jobs_seam_caps_collect_reindex_jobs() {
    let storage = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let new_database = crate::new_database::new_database(storage.as_ref());
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_storage(Arc::clone(&storage), NOW, None).unwrap(),
    );
    let storage_dyn: Arc<dyn Storage> = storage;
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.provision(
        new_database, store, storage_dyn, None,
        OwnerCredentials::new("reindex-max-jobs"),
        EstateProvisionParams {
            estate_name: "Reindex cap test".into(),
            kind: EstateKind::Glk,
            zoom_window_low: 1,
            zoom_window_high: 10,
            framework_profile: "KnowledgeWork".into(),
            sync_mode: SyncMode::None,
            lifetime: EstateLifetime::Durable,
        },
        vec![EmbeddingModelConfig::Deterministic],
    ).expect("provision estate");
    coordinator.set_reindex_max_jobs_for_tests(2);

    for i in 0..5 {
        let frame = CaptureFrame::new(
            format!("legacy capture {i}"), CaptureChannel::Typed, "reindex-cap-tests",
            LatticeAnchor::udc("000"), "reindex-cap-tests", "test-model-v1",
        );
        coordinator.capture(&handle, frame, NOW + i).expect("legacy capture");
    }
    let (_, jobs) = coordinator.collect_reindex_jobs(&handle, NOW)
        .expect("collect reindex jobs").expect("corpus estate");
    assert_eq!(jobs.len(), 2);
}
