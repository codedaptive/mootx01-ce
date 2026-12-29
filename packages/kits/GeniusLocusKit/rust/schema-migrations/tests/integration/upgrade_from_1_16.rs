use std::sync::Arc;

use corpus_kit::EmbeddingModelConfig;
use corpus_kit_providers::default_ensemble;
use genius_locus_kit::coordinator::{EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
use genius_locus_kit::estate_format::{EstateFormatStore, EstateFormatVersion};
use genius_locus_kit::EstateCoordinator;
use genius_locus_kit_migrations::MigrationChainExt;
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use persistence_kit::inmemory::InMemoryStorage;
use persistence_kit::Storage;
use queuekit::{PersistenceKitBackend, QueueBackend, QueueKit};

#[test]
fn upgrade_from_1_16_reads_no_locus_rows() {
    let now = 1_790_400_000_000;
    let base = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    let token = match genius_locus_kit::estate_database_classifier::classify(base.as_ref()).unwrap() {
        genius_locus_kit::EstateDatabaseState::New(token) => token,
        other => panic!("expected a new estate, got {other:?}"),
    };
    let original_store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_storage(Arc::clone(&base), now, None).unwrap());
    let backing: Arc<dyn Storage> = base;
    let mut original = EstateCoordinator::new();
    let original_handle = original.provision(token, original_store, Arc::clone(&backing), None,
        OwnerCredentials::new("posture-upgrade"), EstateProvisionParams {
            estate_name: "Posture upgrade".into(), kind: EstateKind::Glk,
            zoom_window_low: 1, zoom_window_high: 10, framework_profile: "KnowledgeWork".into(),
            sync_mode: SyncMode::None, lifetime: EstateLifetime::Durable,
        }, vec![EmbeddingModelConfig::Deterministic]).unwrap();
    let (storage, log) = crate::estate_format_write_log::CountingStorage::wrap(backing);
    let store: Arc<dyn DrawerStore> = Arc::new(
        InMemoryDrawerStore::with_dyn_storage(Arc::clone(&storage), now, None).unwrap());
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(store, OwnerCredentials::new("posture-upgrade"), 1, 10).unwrap();
    let format = EstateFormatStore::new(Arc::clone(&storage));
    format.stamp(EstateFormatVersion::V1_16, now).unwrap();
    let queue_storage = Arc::new(InMemoryStorage::with_estate(uuid::Uuid::new_v4()));
    PersistenceKitBackend::open_schema(queue_storage.as_ref()).unwrap();
    let queue: QueueKit<Box<dyn QueueBackend>> = QueueKit::new(Box::new(PersistenceKitBackend::new(queue_storage)));
    log.clear();
    let admission = persistence_kit_schema_migrations::mint_schema_upgrade_admission();
    coordinator.upgrade_estate(&handle, Some(&admission), &queue, now, default_ensemble()).unwrap();
    assert!(!log.attempts().iter().any(|call| call == "open:LocusKit"));
    assert!(!log.tables_read().iter().any(|table| matches!(table.as_str(), "drawers" | "kg_facts" | "tunnels")));
    assert_eq!(format.read_if_present().unwrap(), Some(EstateFormatVersion::V1_19));
    coordinator.close(&handle).unwrap();
    original.close(&original_handle).unwrap();
}
