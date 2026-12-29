use std::sync::{Arc, Mutex};
use genius_locus_kit::coordinator::EstateCoordinator;
use locus_kit::{drawer_store::DrawerStore, drawer_store_inmemory::InMemoryDrawerStore, estate_types::OwnerCredentials};
use persistence_kit::error::StorageError;
use vault_kit::{test_seams::{service_over, MemoryVault, ResidentServiceSeams}, DrawerMapping, ReconcileReport, ResidentClock, VaultResidentConfig};
use super::resident_support::NOW;
use crate::common::fault_storage::{fault_storage, FaultPoint};

#[test]
fn resident_aborts_batch_when_lineage_lookup_fails() {
    let (fault, storage) = fault_storage(FaultPoint::QueryIn("drawers", "lineageID"), StorageError::BackendUnavailable { reason: "injected lineage lookup failure".into() });
    let store: Arc<dyn DrawerStore> = Arc::new(InMemoryDrawerStore::with_dyn_storage(storage, NOW, None).unwrap());
    let mut coordinator = EstateCoordinator::new();
    let handle = coordinator.open(store, OwnerCredentials::new("resident-fault"), 0, 100).unwrap();
    let coordinator = Arc::new(Mutex::new(coordinator));
    let vault = MemoryVault::new();
    let clock: ResidentClock = Arc::new(|| NOW);
    let service = service_over(&vault, Arc::clone(&coordinator), handle, VaultResidentConfig { poll_interval_seconds: 3600, estate_poll_seconds: 3600 }, clock);
    service.start().unwrap();
    vault.put("public.md", "# Batch public\nOrdinary public content.");
    vault.put("second.md", "# Batch second\nOrdinary second content.");
    fault.set_armed(true);
    let report = service.check_vault_now();
    fault.set_armed(false);
    service.stop();
    let rows = coordinator.lock().unwrap().drawers_carrying_lineages(&handle, &[DrawerMapping::lineage_id("public"), DrawerMapping::lineage_id("second")]).unwrap();
    assert_eq!(fault.hits(), 1);
    assert_eq!(report, ReconcileReport::default());
    assert!(rows.is_empty());
}
