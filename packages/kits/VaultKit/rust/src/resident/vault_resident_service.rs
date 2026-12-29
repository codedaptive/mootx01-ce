//! `VaultResidentService`: keeps an estate and an Obsidian vault in sync while
//! it runs.

use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use genius_locus_kit::coordinator::EstateCoordinator;
use genius_locus_kit::handle::EstateHandle;

use super::blocked_vault_deletion::BlockedVaultDeletion;
use super::blocked_vault_import::BlockedVaultImport;
use super::cycle_gate::CycleGate;
use super::disk_resident_vault_files::DiskResidentVaultFiles;
use super::resident_clock::ResidentClock;
use super::resident_conflict::ResidentConflict;
use super::resident_vault_files::ResidentVaultFiles;
use super::service_inner::ServiceInner;
use super::shared_state::SharedState;
use super::vault_resident_config::VaultResidentConfig;
use super::vault_watcher::VaultWatcher;

/// The resident vault sync service.
///
/// `start` runs a startup resync, then polls the vault for changes and pushes
/// the estate to the vault on a timer; `stop` ends both. Every cycle (startup
/// resync, vault check, estate export) is admitted one at a time, oldest
/// first. The estate is authoritative: conflicts, blocked deletions and
/// blocked imports are recorded and reported, never applied to the estate.
/// Dropping the service stops it.
///
/// Only notes passing the inbound screen import; only exportable drawers are
/// written to the vault, and paths the screen rejected are left untouched
/// while the rejection stands. A failed import is retried on every estate
/// push, and the push writes nothing while that failure stands. Each cycle
/// that sets a baseline stamps its path in the vault's export manifest, which
/// the next start compares to tell which side changed while stopped (S-36).
pub struct VaultResidentService {
    pub(super) inner: Arc<ServiceInner>,
}

impl VaultResidentService {
    /// A service syncing the estate `handle` of `coordinator` with the vault
    /// on disk at `vault_path`. `now` gives the instant of every record,
    /// import and receipt the service writes (S-544).
    pub fn new(
        coordinator: Arc<Mutex<EstateCoordinator>>,
        handle: EstateHandle,
        vault_path: impl Into<PathBuf>,
        config: VaultResidentConfig,
        now: ResidentClock,
    ) -> Self {
        let files = Arc::new(DiskResidentVaultFiles { vault_path: vault_path.into() });
        Self::with_files(coordinator, handle, files, config, now)
    }

    /// A service whose every vault read and write, its watcher's included,
    /// goes through `files`; `files.vault_path()` names the vault.
    pub(crate) fn with_files(
        coordinator: Arc<Mutex<EstateCoordinator>>,
        handle: EstateHandle,
        files: Arc<dyn ResidentVaultFiles>,
        config: VaultResidentConfig,
        now: ResidentClock,
    ) -> Self {
        let inner = ServiceInner {
            coordinator,
            handle,
            watcher: VaultWatcher::with_files(Arc::clone(&files), config.poll_interval_seconds),
            files,
            gate: CycleGate::new(),
            now,
            estate_poll_interval: Duration::from_secs(config.estate_poll_seconds),
            shared: Arc::new(SharedState::new()),
        };
        Self { inner: Arc::new(inner) }
    }

    /// Stop scheduling cycles: queued cycles return the zero report at once,
    /// and a cycle already admitted finishes without making `stop` wait.
    /// No-op while stopped.
    pub fn stop(&self) {
        // The watcher stops under the state lock so a `start` racing this stop
        // cannot start its watcher before this stop has stopped the old one.
        let mut state = self.inner.shared.lock();
        if !state.running {
            return;
        }
        state.running = false;
        self.inner.gate.close();
        self.inner.shared.wake_estate_poll();
        self.inner.watcher.stop();
    }

    /// Conflicts the estate won, oldest first.
    pub fn pending_conflicts(&self) -> Vec<ResidentConflict> {
        self.inner.shared.lock().pending_conflicts.clone()
    }

    /// Vault deletions reported and not applied to the estate, oldest first.
    pub fn blocked_deletions(&self) -> Vec<BlockedVaultDeletion> {
        self.inner.shared.lock().blocked_deletions.clone()
    }

    /// The operator's list of vault imports to look at, oldest first: inbound
    /// screen rejections and notes imported without a usable stamp (S-545).
    /// Only a screen rejection holds export to its path. Never cleared
    /// automatically.
    pub fn blocked_imports(&self) -> Vec<BlockedVaultImport> {
        self.inner.shared.lock().blocked_imports.clone()
    }
}

impl Drop for VaultResidentService {
    /// A dropped service stops, so its threads end.
    fn drop(&mut self) {
        self.stop();
    }
}
