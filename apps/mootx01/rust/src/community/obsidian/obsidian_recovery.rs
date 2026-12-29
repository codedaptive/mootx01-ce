//! `CommunityObsidianCoordinator::retry` and `::resume_if_enabled`:
//! `moot_community_obsidian_retry`, and the restart the daemon asks for once
//! at launch.

use serde_json::Value;

use super::community_obsidian_coordinator::CommunityObsidianCoordinator;
use super::obsidian_constants::{ACCESS_REVOKED, NOT_RETRYABLE, UNEXPECTED_FAILURE};
use super::obsidian_retry_outcome::ObsidianRetryOutcome;
use super::persisted_sync_state::PersistedSyncState;
use super::runtime_phase::RuntimePhase;

impl CommunityObsidianCoordinator {
    /// refused{sync-not-retryable} unless the sync is enabled and interrupted
    /// (persisted or in the runtime phase), retryably, with an authorization
    /// of this estate's that needs no renewal and names a folder path. Then
    /// clears the persisted interruption and starts the sync: restarted, or,
    /// when the start fails, failed{unexpected-failure} with
    /// interrupted{vault-access-revoked, retryable} persisted.
    pub fn retry(&self) -> Value {
        let mut runtime = self.runtime();
        let refused = || ObsidianRetryOutcome::Refused { reason: NOT_RETRYABLE.into() }.to_json();
        let mut state = self.read_state();
        let runtime_retryable = match runtime.phase {
            RuntimePhase::Interrupted { retryable, .. } => Some(retryable),
            _ => None,
        };
        if !state.enabled || !is_retryable(&state, runtime_retryable) {
            return refused();
        }
        let Some((_, vault)) = self.startable_vault() else { return refused() };
        state.interrupted_reason = None;
        state.interrupted_retryable = None;
        self.write_state(&state);
        runtime.phase = RuntimePhase::Stopped;
        if self.start_service(&mut runtime, &vault).is_err() {
            self.mark_interrupted(&mut runtime, ACCESS_REVOKED, true);
            return ObsidianRetryOutcome::Failed { reason: UNEXPECTED_FAILURE.into() }.to_json();
        }
        ObsidianRetryOutcome::Restarted.to_json()
    }

    /// Starts the sync when the state says enabled and an authorization of
    /// this estate's needs no renewal and names a folder path; a failed start
    /// persists interrupted{vault-access-revoked, retryable}. Anything else
    /// leaves the coordinator stopped.
    pub fn resume_if_enabled(&self) {
        let mut runtime = self.runtime();
        if !self.read_state().enabled {
            return;
        }
        let Some((_, vault)) = self.startable_vault() else { return };
        if self.start_service(&mut runtime, &vault).is_err() {
            self.mark_interrupted(&mut runtime, ACCESS_REVOKED, true);
        }
    }
}

/// Swift's retry guards: a persisted interruption must say retryable, a
/// runtime interruption must be retryable, and one of the two must exist.
fn is_retryable(state: &PersistedSyncState, runtime_retryable: Option<bool>) -> bool {
    let persisted_ok = state.interrupted_reason.is_none() || state.interrupted_retryable == Some(true);
    persisted_ok && runtime_retryable != Some(false) && (runtime_retryable.is_some() || state.interrupted_reason.is_some())
}

#[cfg(test)] #[path = "obsidian_recovery_tests.rs"] mod tests;
