//! `CommunityReviewCoordinator::review_session`: the in-progress session of a
//! kind, rebuilt with its action states, or a new one from the estate now,
//! with the number of records the caller's unlock hides from it.

use std::collections::BTreeSet;

use persistence_kit::timestamp::format_iso8601;
use serde_json::{json, Value};

use super::community_review_coordinator::CommunityReviewCoordinator;
use super::community_review_unlock::CommunityReviewUnlock;
use super::drawer_input::drawer_input;
use super::persisted_review_state::PersistedReviewState;
use super::review_session_outcome::ReviewSessionOutcome;
use super::persisted_session::{PersistedSession, IN_PROGRESS};
use super::reencode_iso8601::reencode_iso8601;
use super::review_state_write_error::ReviewStateWriteError;
use super::sessions_for::sessions_for;
use super::sidecar_key::sidecar_key;
use crate::review::{generate_session_with_state, DrawerInput, ReviewKind};

impl CommunityReviewCoordinator {
    /// The in-progress session of `kind` under `unlock`, rebuilt with its
    /// action states, or a new session from the estate's drawers now. Writes
    /// only the sidecar. The session lists only drawers `unlock` admits; the
    /// drawers it hides are counted in the outcome's `skippedCount` (R-363),
    /// never listed. An absent or unreadable estate is `blocked`
    /// (`daemon-blocked`); a sidecar that cannot be written is `blocked`
    /// (`unexpected-failure`, S-648).
    ///
    /// A stored session whose drawers changed since it was generated (its
    /// rebuilt fingerprint differs from the stored one), or whose stored
    /// generatedAt cannot be read, is removed and replaced by a new session
    /// generated now and stored, so the answer's session has the estate's
    /// current fingerprint and apply does not refuse its actions as
    /// `staleSession`.
    pub fn review_session(&self, kind: ReviewKind, unlock: &CommunityReviewUnlock) -> Value {
        let _serial = self.serialise();
        let Some((drawers, skipped_count)) = self.admitted_and_hidden_drawers(unlock) else {
            return ReviewSessionOutcome::Blocked { reason: "daemon-blocked".into() }.to_json();
        };
        let drawers: Vec<DrawerInput> = drawers.iter().map(drawer_input).collect();
        let mut state = self.read_state();
        let existing = sessions_for(&state, unlock)
            .find(|(_, session)| session.kind == kind.wire_str() && session.completion_state == IN_PROGRESS)
            .map(|(id, session)| (sidecar_key(id, unlock), session.clone()));
        if let Some((key, persisted)) = existing {
            // Only in-progress sessions are resumed, so the status is inProgress.
            // A generatedAt that cannot be read cannot rebuild the session, so
            // the session is replaced, as a stale one is.
            if let Some(generated_at) = reencode_iso8601(&persisted.generated_at) {
                let session = generate_session_with_state(
                    kind,
                    &drawers,
                    &generated_at,
                    &persisted.applied_action_ids.iter().cloned().collect(),
                    &persisted.reversed_action_ids.iter().cloned().collect(),
                    json!({"state": IN_PROGRESS}),
                );
                if session["sourceEstateState"].as_str() == Some(persisted.source_estate_state.as_str()) {
                    return ReviewSessionOutcome::Session { session, skipped_count }.to_json();
                }
            }
            state.sessions.remove(&key);
        }
        match self.start_session(&mut state, kind, &drawers, unlock) {
            Ok(session) => ReviewSessionOutcome::Session { session, skipped_count }.to_json(),
            Err(_) => ReviewSessionOutcome::Blocked { reason: "unexpected-failure".into() }.to_json(),
        }
    }

    /// Generates a session of `kind` now, stores it in progress under
    /// `unlock` and writes the sidecar.
    fn start_session(
        &self,
        state: &mut PersistedReviewState,
        kind: ReviewKind,
        drawers: &[DrawerInput],
        unlock: &CommunityReviewUnlock,
    ) -> Result<Value, ReviewStateWriteError> {
        let now = format_iso8601((self.clock)());
        let session = generate_session_with_state(
            kind,
            drawers,
            &now,
            &BTreeSet::new(),
            &BTreeSet::new(),
            json!({"state": IN_PROGRESS}),
        );
        let session_id = session["id"].as_str().unwrap_or_default().to_string();
        let persisted = PersistedSession {
            applied_action_ids: vec![],
            completed_at: None,
            completion_state: IN_PROGRESS.into(),
            completion_summary: None,
            generated_at: now,
            kind: kind.wire_str().into(),
            resolved_group_ids: vec![],
            reversed_action_ids: vec![],
            source_estate_state: session["sourceEstateState"].as_str().unwrap_or_default().to_string(),
        };
        state.sessions.insert(sidecar_key(&session_id, unlock), persisted);
        self.write_state(state)?;
        Ok(session)
    }
}
