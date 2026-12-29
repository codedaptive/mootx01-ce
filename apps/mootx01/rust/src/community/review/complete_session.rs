//! `CommunityReviewCoordinator::complete_session`: completes a review session
//! and returns its durable receipt, with Swift's completion summary.

use persistence_kit::timestamp::format_iso8601;
use serde_json::{json, Value};
use uuid::Uuid;

use super::community_review_coordinator::CommunityReviewCoordinator;
use super::community_review_unlock::CommunityReviewUnlock;
use super::action_outcome::action_outcome;
use super::envelope::envelope;
use super::persisted_session::COMPLETED;
use super::receipt::receipt;
use super::sidecar_key::sidecar_key;

impl CommunityReviewCoordinator {
    /// Completes a session and returns its durable receipt.
    pub fn complete_session(&self, session_id: Uuid, unlock: &CommunityReviewUnlock) -> Value {
        let _serial = self.serialise();
        let session = session_id.to_string();
        let key = sidecar_key(&session, unlock);
        let mut state = self.read_state();
        let Some(persisted) = state.sessions.get_mut(&key) else {
            return action_outcome("refused", Some("action-refused"));
        };
        if persisted.completion_state == COMPLETED {
            return action_outcome("refused", Some("action-refused"));
        }
        let summary = completion_summary(
            &persisted.kind,
            persisted.applied_action_ids.len(),
            persisted.resolved_group_ids.len(),
        );
        let completed_at = format_iso8601((self.clock)());
        persisted.completion_state = COMPLETED.into();
        persisted.completed_at = Some(completed_at.clone());
        persisted.completion_summary = Some(summary.clone());
        if self.write_state(&state).is_err() {
            return action_outcome("failed", Some("unexpected-failure"));
        }
        envelope(json!({"outcome": "completed", "receipt": receipt(&session, &completed_at, &summary)}))
    }
}

/// Swift's summary: the kind `capitalized` ("endOfDay" → "Endofday"), then the
/// applied and resolved counts when non-zero.
fn completion_summary(kind: &str, applied: usize, resolved: usize) -> String {
    let mut chars = kind.chars();
    let capitalized: String = chars
        .next()
        .map(|first| first.to_uppercase().chain(chars.flat_map(char::to_lowercase)).collect())
        .unwrap_or_default();
    let mut parts = vec![format!("{capitalized} review completed")];
    if applied > 0 {
        parts.push(format!("with {applied} action{}", if applied == 1 { "" } else { "s" }));
    }
    if resolved > 0 {
        parts.push(format!("and {resolved} duplicate resolution{}", if resolved == 1 { "" } else { "s" }));
    }
    format!("{}.", parts.join(" "))
}

#[cfg(test)]
#[path = "complete_session_tests.rs"]
mod tests;
