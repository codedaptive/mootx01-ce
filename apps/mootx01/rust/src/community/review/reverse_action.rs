//! `CommunityReviewCoordinator::reverse_action`: reverses an applied review
//! action.

use serde_json::Value;
use uuid::Uuid;

use super::community_review_coordinator::CommunityReviewCoordinator;
use super::community_review_unlock::CommunityReviewUnlock;
use super::action_outcome::action_outcome;
use super::is_valid_action::is_valid_action;
use super::sidecar_key::sidecar_key;

impl CommunityReviewCoordinator {
    /// Reverses an applied action; it stays in the applied list.
    pub fn reverse_action(&self, action_id: Uuid, session_id: Uuid, unlock: &CommunityReviewUnlock) -> Value {
        let _serial = self.serialise();
        let action = action_id.to_string();
        let key = sidecar_key(&session_id.to_string(), unlock);
        let mut state = self.read_state();
        let Some(mut persisted) = state.sessions.get(&key).cloned() else {
            return action_outcome("refused", Some("action-refused"));
        };
        let Some(drawers) = self.admitted_drawers(unlock) else {
            return action_outcome("failed", Some("unexpected-failure"));
        };
        if !is_valid_action(&action, &session_id.to_string(), &drawers) {
            return action_outcome("refused", Some("action-refused"));
        }
        let is_applied = persisted.applied_action_ids.contains(&action);
        let is_reversed = persisted.reversed_action_ids.contains(&action);
        if !is_applied || is_reversed {
            return action_outcome("refused", Some("action-refused"));
        }
        persisted.reversed_action_ids.push(action);
        state.sessions.insert(key, persisted);
        if self.write_state(&state).is_err() {
            return action_outcome("failed", Some("unexpected-failure"));
        }
        action_outcome("applied", None)
    }
}
