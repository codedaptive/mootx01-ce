//! `CommunityObsidianCoordinator::status` and `::authorization`:
//! `moot_community_obsidian_status` and `moot_community_obsidian_authorization`.

use persistence_kit::timestamp::{format_iso8601, parse_iso8601};
use serde_json::Value;

use super::community_obsidian_coordinator::CommunityObsidianCoordinator;
use super::obsidian_authorization::ObsidianAuthorization;
use super::obsidian_constants::{ACCESS_REVOKED, AUTHORIZATION_MISSING};
use super::runtime_phase::RuntimePhase;
use super::status_envelope::status_envelope;
use crate::obsidian::ObsidianStatus;

impl CommunityObsidianCoordinator {
    /// The sync status, by Swift's rules in order: no authorization for this
    /// estate is blocked{vault-authorization-missing} with no checkpoint; an
    /// authorization that needs renewal is interrupted{vault-access-revoked,
    /// retryable}; disabled is paused; a persisted interruption with both its
    /// fields is interrupted with them; then the runtime phase: starting,
    /// interrupted, else idle. The checkpoint is re-encoded as Swift parses
    /// and writes it (`.fffZ`); it and the record count are shown together
    /// or not at all, and unreadable checkpoint text shows neither.
    pub fn status(&self) -> Value {
        let runtime = self.runtime();
        let state = self.read_state();
        let Some(auth) = self.own_authorization() else {
            return status_envelope(&ObsidianStatus::Blocked {
                reason: AUTHORIZATION_MISSING.into(),
                checkpoint_at: None,
                record_count: None,
            });
        };
        let checkpoint_at = state.checkpoint_at.as_deref().and_then(parse_iso8601).map(format_iso8601);
        let record_count = state.record_count;
        let interrupted = |reason: &str, retryable: bool| ObsidianStatus::Interrupted {
            reason: reason.into(),
            retryable,
            pending_count: None,
            total_count: None,
            checkpoint_at: checkpoint_at.clone(),
            record_count,
        };
        let status = if auth.needs_renewal {
            interrupted(ACCESS_REVOKED, true)
        } else if !state.enabled {
            ObsidianStatus::Paused { checkpoint_at: checkpoint_at.clone(), record_count }
        } else if let (Some(reason), Some(retryable)) = (&state.interrupted_reason, state.interrupted_retryable) {
            interrupted(reason, retryable)
        } else {
            match &runtime.phase {
                RuntimePhase::Starting => ObsidianStatus::Starting,
                RuntimePhase::Interrupted { reason, retryable } => interrupted(reason, *retryable),
                RuntimePhase::Stopped | RuntimePhase::Running { .. } => {
                    ObsidianStatus::Idle { checkpoint_at: checkpoint_at.clone(), record_count }
                }
            }
        };
        status_envelope(&status)
    }

    /// missing when no authorization of this estate's is stored;
    /// needsRenewal when it needs renewal and names its reason; else valid.
    pub fn authorization(&self) -> Value {
        let _runtime = self.runtime();
        match self.own_authorization() {
            None => ObsidianAuthorization::Missing,
            Some(auth) => match (auth.needs_renewal, auth.renewal_reason) {
                (true, Some(reason)) => {
                    ObsidianAuthorization::NeedsRenewal { vault_url: auth.vault_url, display_name: auth.display_name, reason }
                }
                _ => ObsidianAuthorization::Valid { vault_url: auth.vault_url, display_name: auth.display_name },
            },
        }
        .to_json()
    }
}
