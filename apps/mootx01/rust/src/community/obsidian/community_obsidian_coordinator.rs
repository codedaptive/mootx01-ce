//! `CommunityObsidianCoordinator`: the Obsidian family's layout directory,
//! estate, sync service, clock and state lock, and the sidecar reads and
//! writes the endpoints share. The endpoints are `impl` files beside it:
//! obsidian_reads.rs, obsidian_switches.rs, obsidian_recovery.rs and
//! obsidian_service.rs.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use uuid::Uuid;

use super::obsidian_constants::{AUTHORIZATION_FILE, STATE_FILE};
use super::obsidian_runtime::ObsidianRuntime;
use super::persisted_authorization::PersistedAuthorization;
use super::persisted_sync_state::PersistedSyncState;
use super::runtime_phase::RuntimePhase;
use super::vault_sync::VaultSync;
use super::write_obsidian_sidecar::write_obsidian_sidecar;
use crate::community::estate_lifecycle::read_json;
use crate::community::resolve_bookmark;

/// Serves the six Obsidian endpoints (Swift `CommunityObsidianCoordinator`)
/// over two sidecars in the layout directory, `obsidian-authorization.json`
/// and `obsidian-state.json`, and a `VaultSync` it starts and stops. Each
/// endpoint holds the one state lock for its whole run, the sync start
/// included, so `status` waits for a start in progress rather than answering
/// `starting`. This differs from Swift, whose actor interleaves at its awaits
/// and can answer `starting` during a start. A clone shares the same state;
/// the health-check thread runs on one.
#[derive(Clone)]
pub struct CommunityObsidianCoordinator {
    pub(super) layout_dir: PathBuf,
    pub(super) estate_id: Uuid,
    pub(super) sync: Arc<dyn VaultSync>,
    pub(super) now: Arc<dyn Fn() -> i64 + Send + Sync>,
    pub(super) health_check: Option<Duration>,
    runtime: Arc<Mutex<ObsidianRuntime>>,
}

impl CommunityObsidianCoordinator {
    /// A stopped coordinator for `estate_id`. `now` gives the time in epoch
    /// milliseconds. `health_check: Some(every)` starts a thread with each
    /// successful start that checks the vault folder every `every` (Swift's
    /// default is 30 s); `None` leaves the checks to `check_health`.
    pub fn new(
        layout_dir: PathBuf,
        estate_id: Uuid,
        sync: Arc<dyn VaultSync>,
        now: Arc<dyn Fn() -> i64 + Send + Sync>,
        health_check: Option<Duration>,
    ) -> Self {
        let runtime = ObsidianRuntime { phase: RuntimePhase::Stopped, starts: 0 };
        Self { layout_dir, estate_id, sync, now, health_check, runtime: Arc::new(Mutex::new(runtime)) }
    }

    /// The state lock. A poisoned lock is taken as it is: the phase and the
    /// start count are each set in one assignment, so neither is half-made.
    pub(crate) fn runtime(&self) -> MutexGuard<'_, ObsidianRuntime> {
        self.runtime.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The authorization sidecar, whichever estate wrote it; `None` when it is
    /// absent or unreadable.
    pub(super) fn read_authorization(&self) -> Option<PersistedAuthorization> {
        read_json(&self.layout_dir.join(AUTHORIZATION_FILE))
    }

    /// The authorization, only when this estate granted it.
    pub(super) fn own_authorization(&self) -> Option<PersistedAuthorization> {
        self.read_authorization().filter(|auth| auth.estate_id == self.estate_id)
    }

    /// This estate's authorization and the folder it names, when it needs no
    /// renewal and its URL names a folder path (Swift's guards before a start).
    pub(super) fn startable_vault(&self) -> Option<(PersistedAuthorization, PathBuf)> {
        let auth = self.own_authorization().filter(|auth| !auth.needs_renewal)?;
        let vault = resolve_bookmark(auth.vault_url.as_bytes())?;
        Some((auth, vault))
    }

    pub(super) fn write_authorization(&self, auth: &PersistedAuthorization) {
        write_obsidian_sidecar(&self.layout_dir.join(AUTHORIZATION_FILE), auth);
    }

    /// The state sidecar; the default when it is absent or unreadable.
    pub(super) fn read_state(&self) -> PersistedSyncState {
        read_json(&self.layout_dir.join(STATE_FILE)).unwrap_or_default()
    }

    pub(super) fn write_state(&self, state: &PersistedSyncState) {
        write_obsidian_sidecar(&self.layout_dir.join(STATE_FILE), state);
    }
}
