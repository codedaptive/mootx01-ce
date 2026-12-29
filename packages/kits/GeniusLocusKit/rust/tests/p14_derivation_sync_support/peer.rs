// One sync peer: an estate replica with its federation engine, and the
// derivation transfer manifest it syncs under.

use std::sync::Arc;

use convergence_kit::{FederationRelay, FederationSyncEngine, LocalIdentity, SyncEngine, SyncManifest};
use genius_locus_kit::{EstateCoordinator, EstateHandle,
    derivation_receiver::DerivationTransferTables,
    derivation_sync_storage::DerivationSyncStorage,
    derivations::DerivationStore};
use locus_kit::{adjectives::AdjectiveSensitivity,
    drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore,
    estate_types::OwnerCredentials, fact_derivation_binding::FactDerivationBindingStore,
    fact_enumeration::FactCanonicalValueStore};
use persistence_kit::{inmemory::InMemoryStorage, Storage};
use uuid::Uuid;

use super::birthday_extractor::BirthdayExtractor;
use super::shared_fixture::{fixture, NOW};

pub(crate) struct Peer {
    pub(crate) coordinator: EstateCoordinator,
    pub(crate) handle: EstateHandle,
    pub(crate) store: Arc<InMemoryDrawerStore>,
    pub(crate) storage: Arc<dyn Storage>,
    pub(crate) sync_storage: Arc<DerivationSyncStorage>,
    pub(crate) engine: FederationSyncEngine,
    pub(crate) identity: Arc<LocalIdentity>,
    pub(crate) relay: Arc<FederationRelay>,
    pub(crate) extractor: Arc<BirthdayExtractor>,
}
/// Stops the sync engine's observer workers when the peer is dropped, including on panic unwind.
impl Drop for Peer {
    fn drop(&mut self) {
        let _ = self.engine.disable();
    }
}
pub(crate) fn manifest() -> SyncManifest {
    let manifest = DerivationTransferTables::manifest("p14-artifact-sync");
    let names: Vec<_> = manifest.tables.iter().map(|t| t.name.as_str()).collect();
    for local in fixture()["localOnly"].as_array().unwrap() {
        assert!(!names.contains(&local.as_str().unwrap()), "local acceptance must not sync");
    }
    manifest
}
pub(crate) fn peer_manifest(peer: &Peer) -> SyncManifest {
    let mut configured = manifest();
    configured.outbound_authorizer = Some(peer.sync_storage.clone());
    configured
}
pub(crate) fn peer(id: Uuid, relay: Arc<FederationRelay>) -> Peer {
    let backend = Arc::new(InMemoryStorage::with_estate(id));
    // Sync peers are two replicas of one logical estate. Storage configuration
    // alone does not seed the Locus manifest identity; reopen after setting it.
    let seed = InMemoryDrawerStore::with_storage(backend.clone(), NOW, None).unwrap();
    seed.set_meta("estate_uuid", &id.to_string()).unwrap();
    drop(seed);
    let store = Arc::new(InMemoryDrawerStore::with_storage(backend.clone(), NOW, None).unwrap());
    let storage: Arc<dyn Storage> = backend;
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(store.clone() as Arc<dyn DrawerStore>,
        OwnerCredentials::new("p14-peer"), 0, 100).unwrap();
    assert_eq!(Uuid::from_bytes(handle.estate_uuid), id);
    genius_locus_kit::hydration::open_estate_layout(storage.as_ref()).unwrap();
    storage.open(&DerivationStore::schema_declaration()).unwrap();
    storage.open(&FactDerivationBindingStore::schema_declaration()).unwrap();
    storage.open(&FactCanonicalValueStore::schema_declaration()).unwrap();
    coordinator.permit_fact_extraction_for_testing(&handle, NOW).unwrap();
    let sync_storage = Arc::new(DerivationSyncStorage::with_source_access(Arc::new(
        locus_kit::sensitivity_filtered_storage::SensitivityFilteredStorage::new(storage.clone(), AdjectiveSensitivity::Elevated,
            Arc::new(|| NOW))),
        Arc::new(|_, _| Ok(true))));
    let identity = Arc::new(LocalIdentity::generate());
    let engine = FederationSyncEngine::new(identity.clone(), relay.clone());
    Peer { coordinator, handle, store, storage, sync_storage, engine, identity, relay,
        extractor: Arc::new(BirthdayExtractor::new()) }
}
