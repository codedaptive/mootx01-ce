//! `service_over`: a resident service over an in-memory vault.

use std::sync::{Arc, Mutex};

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;

use super::memory_vault::MemoryVault;
use crate::resident::resident_clock::ResidentClock;
use crate::resident::vault_resident_config::VaultResidentConfig;
use crate::resident::vault_resident_service::VaultResidentService;

/// A `VaultResidentService` syncing the estate `handle` of `coordinator` with
/// `vault`, through `VaultResidentService::with_files`.
pub fn service_over(
    vault: &MemoryVault,
    coordinator: Arc<Mutex<EstateCoordinator>>,
    handle: EstateHandle,
    config: VaultResidentConfig,
    now: ResidentClock,
) -> VaultResidentService {
    VaultResidentService::with_files(coordinator, handle, vault.0.clone(), config, now)
}
