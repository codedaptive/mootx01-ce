//! `ResidentVaultSync`: the Obsidian coordinator's vault sync over VaultKit's
//! resident service on the served estate (Swift's daemon gives its
//! `CommunityObsidianCoordinator` a `VaultResidentService` the same way).
//! Built with `vault-resident-hook`.
//!
//! No test file of its own: it needs a real opened estate and VaultKit's
//! resident service, which is an integration test.

use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};

use vault_kit::{ResidentClock, VaultResidentConfig, VaultResidentService};

use super::obsidian::VaultSync;
use super::served_estate::ServedEstate;

/// One resident service at a time, for the vault the coordinator last
/// started. `now` is the services' clock in epoch milliseconds.
pub struct ResidentVaultSync {
    served: ServedEstate,
    now: ResidentClock,
    current: Mutex<Option<VaultResidentService>>,
}

impl ResidentVaultSync {
    /// No service yet; `start` builds one.
    pub fn new(served: ServedEstate, now: ResidentClock) -> Self {
        Self { served, now, current: Mutex::new(None) }
    }

    /// The running service's slot. A poisoned lock is taken as it is: the slot
    /// is set or taken in one step, so it is never half-made.
    fn current(&self) -> MutexGuard<'_, Option<VaultResidentService>> {
        self.current.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl VaultSync for ResidentVaultSync {
    /// Builds a service for `vault` with Swift's default intervals (watcher
    /// poll 10 s, estate poll 60 s) and starts it: the startup resync, then
    /// the watcher. A service that starts replaces the one held; one that
    /// cannot start is dropped (its `Drop` stops it) and `Err` holds VaultKit's
    /// message, such as a vault directory that is not found.
    fn start(&self, vault: &Path) -> Result<(), String> {
        let service = VaultResidentService::new(
            self.served.coordinator.clone(),
            self.served.handle,
            vault,
            VaultResidentConfig { poll_interval_seconds: 10, estate_poll_seconds: 60 },
            self.now.clone(),
        );
        service.start().map_err(|error| error.to_string())?;
        *self.current() = Some(service);
        Ok(())
    }

    /// Stops the held service and drops it; nothing happens when none is held.
    fn stop(&self) {
        if let Some(service) = self.current().take() {
            service.stop();
        }
    }
}
