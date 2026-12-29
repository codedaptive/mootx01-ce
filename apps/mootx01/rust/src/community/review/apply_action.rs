//! `CommunityReviewCoordinator::apply_action`: applies one review action.

use serde_json::Value;
use uuid::Uuid;

use super::community_review_coordinator::CommunityReviewCoordinator;
use super::community_review_unlock::CommunityReviewUnlock;
use super::action_outcome::action_outcome;
use super::fingerprint::fingerprint;
use super::is_valid_action::is_valid_action;
use super::sidecar_key::sidecar_key;

impl CommunityReviewCoordinator {
    /// Applies one review action (Swift `applyAction`, checks in its order).
    pub fn apply_action(&self, action_id: Uuid, session_id: Uuid, unlock: &CommunityReviewUnlock) -> Value {
        let _serial = self.serialise();
        let action = action_id.to_string();
        let key = sidecar_key(&session_id.to_string(), unlock);
        let mut state = self.read_state();
        let Some(mut persisted) = state.sessions.get(&key).cloned() else {
            return action_outcome("staleSession", None);
        };
        let Some(drawers) = self.admitted_drawers(unlock) else {
            return action_outcome("failed", Some("unexpected-failure"));
        };
        if !is_valid_action(&action, &session_id.to_string(), &drawers) {
            return action_outcome("refused", Some("action-refused"));
        }
        let is_applied = persisted.applied_action_ids.contains(&action);
        let is_reversed = persisted.reversed_action_ids.contains(&action);
        if is_applied && !is_reversed {
            return action_outcome("alreadyApplied", None);
        }
        // The engine's filter: system: drawers are not in a session's fingerprint.
        let unchanged =
            fingerprint(&drawers, |d| !d.added_by.starts_with("system:")) == persisted.source_estate_state;
        match (is_applied, unchanged) {
            (true, false) => return action_outcome("conflict", Some("action-conflict")),
            (true, true) => persisted.reversed_action_ids.retain(|id| *id != action),
            (false, false) => return action_outcome("staleSession", None),
            (false, true) => {}
        }
        if !persisted.applied_action_ids.contains(&action) {
            persisted.applied_action_ids.push(action);
        }
        state.sessions.insert(key, persisted);
        if self.write_state(&state).is_err() {
            return action_outcome("failed", Some("unexpected-failure"));
        }
        action_outcome("applied", None)
    }
}
