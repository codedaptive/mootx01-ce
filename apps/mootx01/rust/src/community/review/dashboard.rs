//! `CommunityReviewCoordinator::dashboard`: the three review kinds and their
//! status, read from the sidecar alone.

use serde_json::{json, Value};

use super::community_review_coordinator::CommunityReviewCoordinator;
use super::community_review_unlock::CommunityReviewUnlock;
use super::envelope::envelope;
use super::persisted_review_state::PersistedReviewState;
use super::persisted_session::{COMPLETED, IN_PROGRESS};
use super::receipt::receipt;
use super::reencode_iso8601::reencode_iso8601;
use super::sessions_for::sessions_for;
use crate::community::contract::parse_wire_uuid;
use crate::review::ReviewKind;

const ALL_KINDS: [ReviewKind; 3] = [ReviewKind::Morning, ReviewKind::EndOfDay, ReviewKind::Weekly];

impl CommunityReviewCoordinator {
    /// The three review kinds and their status under `unlock`. Reads only the
    /// sidecar, never the estate.
    pub fn dashboard(&self, unlock: &CommunityReviewUnlock) -> Value {
        let _serial = self.serialise();
        let state = self.read_state();
        let modes: Vec<Value> = ALL_KINDS.iter().map(|kind| mode_for(*kind, &state, unlock)).collect();
        envelope(json!({"modes": modes}))
    }
}

/// A kind's dashboard mode: its in-progress session, else a completed one
/// (`available` when its receipt fields are unreadable), else due.
fn mode_for(kind: ReviewKind, state: &PersistedReviewState, unlock: &CommunityReviewUnlock) -> Value {
    let kind_name = kind.wire_str();
    let of_kind = || sessions_for(state, unlock).filter(|(_, session)| session.kind == kind_name);
    if let Some((id, _)) = of_kind().find(|(_, session)| session.completion_state == IN_PROGRESS) {
        return match parse_wire_uuid(id) {
            Some(session_id) => json!({"kind": kind_name, "status": "inProgress", "sessionID": session_id.to_string()}),
            None => json!({"kind": kind_name, "status": "due"}),
        };
    }
    if let Some((id, session)) = of_kind().find(|(_, session)| session.completion_state == COMPLETED) {
        let completed_at = session.completed_at.as_deref().and_then(reencode_iso8601);
        return match (parse_wire_uuid(id), completed_at, &session.completion_summary) {
            (Some(session_id), Some(completed_at), Some(summary)) => json!({
                "kind": kind_name,
                "status": "completed",
                "receipt": receipt(&session_id.to_string(), &completed_at, summary),
            }),
            _ => json!({"kind": kind_name, "status": "available"}),
        };
    }
    json!({"kind": kind_name, "status": "due"})
}
