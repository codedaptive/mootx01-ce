//! `CommunityObsidianCoordinator`'s service lifecycle: starting and stopping
//! the sync, the checkpoint after a start, the vault health check and its
//! thread, and the interruption and renewal marks.

use std::path::Path;
use std::thread;
use std::time::Duration;

use persistence_kit::timestamp::format_iso8601;

use super::community_obsidian_coordinator::CommunityObsidianCoordinator;
use super::count_vault_notes::count_vault_notes;
use super::obsidian_constants::ACCESS_REVOKED;
use super::obsidian_runtime::ObsidianRuntime;
use super::persisted_authorization::PersistedAuthorization;
use super::runtime_phase::RuntimePhase;

impl CommunityObsidianCoordinator {
    /// One health tick (Swift's health-check task body). Only while running:
    /// when the vault is no longer a directory, it stops the sync, persists
    /// interrupted{vault-access-revoked, retryable}, and marks the stored
    /// authorization, whichever estate wrote it, as needing renewal for the
    /// same reason. Otherwise it changes nothing.
    pub fn check_health(&self) {
        let mut runtime = self.runtime();
        let RuntimePhase::Running { vault } = &runtime.phase else { return };
        if vault.is_dir() {
            return;
        }
        self.stop_service(&mut runtime);
        self.mark_interrupted(&mut runtime, ACCESS_REVOKED, true);
        if let Some(auth) = self.read_authorization() {
            self.mark_needs_renewal(auth, ACCESS_REVOKED);
        }
    }

    /// Stops any running sync, then starts it on `vault`: phase starting, the
    /// sync's start (its startup resync), phase running, and the checkpoint:
    /// `checkpointAt` now and `recordCount` the vault's notes. Then the
    /// health-check thread, when one is configured. A failed start leaves the
    /// phase starting and the sidecars as they were; the caller marks the
    /// interruption.
    pub(crate) fn start_service(&self, runtime: &mut ObsidianRuntime, vault: &Path) -> Result<(), String> {
        self.stop_service(runtime);
        runtime.phase = RuntimePhase::Starting;
        self.sync.start(vault)?;
        runtime.phase = RuntimePhase::Running { vault: vault.to_path_buf() };
        runtime.starts += 1;
        let mut state = self.read_state();
        state.checkpoint_at = Some(format_iso8601((self.now)()));
        state.record_count = Some(count_vault_notes(vault));
        self.write_state(&state);
        if let Some(every) = self.health_check {
            self.spawn_health_check(every, runtime.starts);
        }
        Ok(())
    }

    /// Stops the sync when it is running, and leaves a running or starting
    /// phase stopped; an interruption stays as it is.
    pub(crate) fn stop_service(&self, runtime: &mut ObsidianRuntime) {
        match runtime.phase {
            RuntimePhase::Running { .. } => {
                self.sync.stop();
                runtime.phase = RuntimePhase::Stopped;
            }
            RuntimePhase::Starting => runtime.phase = RuntimePhase::Stopped,
            RuntimePhase::Stopped | RuntimePhase::Interrupted { .. } => {}
        }
    }

    /// Sets the runtime phase and persists the interruption in the state.
    pub(crate) fn mark_interrupted(&self, runtime: &mut ObsidianRuntime, reason: &str, retryable: bool) {
        runtime.phase = RuntimePhase::Interrupted { reason: reason.into(), retryable };
        let mut state = self.read_state();
        state.interrupted_reason = Some(reason.into());
        state.interrupted_retryable = Some(retryable);
        self.write_state(&state);
    }

    pub(super) fn mark_needs_renewal(&self, mut auth: PersistedAuthorization, reason: &str) {
        auth.needs_renewal = true;
        auth.renewal_reason = Some(reason.into());
        self.write_authorization(&auth);
    }

    /// A thread for start number `start` that sleeps `every`, then ticks
    /// `check_health`, until the phase is no longer running on that start.
    /// It holds a clone, so it ends at its first wake after a stop.
    fn spawn_health_check(&self, every: Duration, start: u64) {
        let coordinator = self.clone();
        thread::spawn(move || loop {
            thread::sleep(every);
            if !coordinator.is_running_start(start) {
                break;
            }
            coordinator.check_health();
        });
    }

    fn is_running_start(&self, start: u64) -> bool {
        let runtime = self.runtime();
        runtime.starts == start && matches!(runtime.phase, RuntimePhase::Running { .. })
    }
}
