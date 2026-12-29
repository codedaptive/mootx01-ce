//! `ServiceInner`: what a `VaultResidentService` shares with its watcher tick
//! and estate-poll threads.

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;
use locus_kit::drawer::Drawer;
use uuid::Uuid;

use super::cycle_gate::CycleGate;
use super::cycle_stage::CycleStage;
use super::import_stage::ImportStage;
use super::resident_clock::ResidentClock;
use super::resident_vault_files::ResidentVaultFiles;
use super::shared_state::SharedState;
use super::vault_watcher::VaultWatcher;
use crate::error::{verb_dispatch_failure, VaultKitError};
use crate::lock_coordinator::lock_coordinator;

pub(super) struct ServiceInner {
    pub(super) coordinator: Arc<Mutex<EstateCoordinator>>,
    pub(super) handle: EstateHandle,
    pub(super) files: Arc<dyn ResidentVaultFiles>,
    pub(super) watcher: VaultWatcher,
    pub(super) gate: CycleGate,
    pub(super) now: ResidentClock,
    pub(super) estate_poll_interval: Duration,
    /// Shared with the estate-poll thread, which waits on its signal.
    pub(super) shared: Arc<SharedState>,
}

impl ServiceInner {
    /// True while the service runs.
    pub(super) fn is_running(&self) -> bool {
        self.shared.lock().running
    }

    /// True while the run `token` is the service's current run.
    pub(super) fn is_current(&self, token: u64) -> bool {
        let state = self.shared.lock();
        state.running && state.run_token == token
    }

    /// Call the cycle hook, if one is set, outside the state lock.
    pub(super) fn run_hook(&self, stage: CycleStage) {
        let hook = self.shared.lock().cycle_hook.clone();
        if let Some(hook) = hook {
            hook(stage);
        }
    }

    /// Call the import hook, if one is set, outside the state lock.
    pub(super) fn run_import_hook(&self, stage: ImportStage) {
        let hook = self.shared.lock().import_hook.clone();
        if let Some(hook) = hook {
            hook(stage);
        }
    }

    pub(super) fn coordinator(&self) -> MutexGuard<'_, EstateCoordinator> {
        lock_coordinator(&self.coordinator)
    }

    pub(super) fn drawers_carrying(&self, lineages: &[Uuid]) -> Result<Vec<Drawer>, VaultKitError> {
        self.coordinator()
            .drawers_carrying_lineages(&self.handle, lineages)
            .map_err(verb_dispatch_failure)
    }
}
