use std::sync::Arc;

use corpus_kit::corpus::EmbeddingModelConfig;
use genius_locus_kit::coordinator::{EstateKind, EstateLifetime, EstateProvisionParams, SyncMode};
use genius_locus_kit::estate_database_classifier::{classify, EstateDatabaseState};
use genius_locus_kit::glk_fact_derivation_acceptance_source::GlkFactDerivationAcceptanceSource;
use genius_locus_kit::{hydration, EstateCoordinator};
use locus_kit::drawer_store::DrawerStore;
use locus_kit::drawer_store_inmemory::InMemoryDrawerStore;
use locus_kit::estate_types::OwnerCredentials;
use locus_kit::fact_derivation_acceptance_source::FactDerivationAcceptanceSource;
use locus_kit::fact_derivation_binding::FactDerivationBindingStore;
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use uuid::Uuid;

const NOW: i64 = 1_700_000_000;

#[test]
fn open_with_policy_installs_acceptance_source() {
    for (name, frozen) in [("writable", false), ("frozen", true)] {
        let concrete = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
        let token = match classify(concrete.as_ref()).unwrap() {
            EstateDatabaseState::New(token) => token,
            other => panic!("{name}: expected new storage, got {other:?}"),
        };
        let storage: Arc<dyn Storage> = concrete.clone();
        let provision_store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_storage(concrete.clone(), NOW, None).unwrap());
        let mut provisioner = EstateCoordinator::new();
        provisioner.provision(token, provision_store, Arc::clone(&storage), None, OwnerCredentials::new("owner"), EstateProvisionParams {
            estate_name: "Source install".into(), kind: EstateKind::LocusOnly,
            zoom_window_low: 1, zoom_window_high: 10, framework_profile: "KnowledgeWork".into(),
            sync_mode: SyncMode::None, lifetime: EstateLifetime::Ephemeral,
        }, vec![EmbeddingModelConfig::Deterministic]).unwrap();
        let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_storage(concrete, NOW, None).unwrap());
        let mut coordinator = EstateCoordinator::new();
        coordinator.open_with_policy(Arc::clone(&store), OwnerCredentials::new("owner"), 1, 10, false, frozen).unwrap();
        assert!(store.fact_derivation_acceptance_source().is_some(), "{name}");
        let source = GlkFactDerivationAcceptanceSource::new(Arc::clone(&storage));
        assert_eq!(source.carries_binding_protocol_by_estate_format(), Ok(true), "{name}: format");
        assert_eq!(FactDerivationBindingStore::has_protocol_schema(storage.as_ref()), Ok(true), "{name}: direct probe");
    }
}

#[test]
fn glk_derive_branch_installs_acceptance_source() {
    let (mut coordinator, handle) = crate::node_tree_support::open();
    let id = coordinator.glk_derive_branch("source installation", &handle, NOW).unwrap();
    let branch = coordinator.branch_handle_for(id).unwrap();
    assert!(branch.branch_estate_for_tests().has_fact_derivation_acceptance_source());
}

#[test]
fn open_hydrating_installs_acceptance_source() {
    let durable = InMemoryStorage::with_estate(Uuid::new_v4());
    let memory = Arc::new(InMemoryStorage::with_estate(Uuid::new_v4()));
    let hydrated = hydration::open_hydrating(memory, &durable, OwnerCredentials::new("owner"), NOW).unwrap();
    assert!(hydrated.recall_store.fact_derivation_acceptance_source().is_some());
}
