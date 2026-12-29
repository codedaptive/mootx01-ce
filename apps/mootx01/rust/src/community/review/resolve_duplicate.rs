//! `CommunityReviewCoordinator::resolve_duplicate`: resolves a duplicate group
//! by tombstoning its older drawers under the caller's unlock, and the expunge
//! walk over those drawers.

use serde_json::Value;
use uuid::Uuid;

use super::community_review_coordinator::CommunityReviewCoordinator;
use super::community_review_unlock::CommunityReviewUnlock;
use super::resolution_tally::ResolutionTally;
use super::action_outcome::action_outcome;
use super::drawer_input::drawer_input;
use super::find_validated_group::find_validated_group;
use super::fingerprint::fingerprint;
use super::review_expunge_error::ReviewExpungeError;
use super::sidecar_key::sidecar_key;
use crate::review::DrawerInput;

const RESOLUTION_REASON: &str = "duplicate-resolution";

impl CommunityReviewCoordinator {
    /// Resolves a duplicate group by tombstoning its older drawers under the
    /// caller's unlock (Swift `resolveDuplicate`, checks in its order). The
    /// estate is written before the sidecar marks the group resolved.
    pub fn resolve_duplicate(
        &self,
        group_id: Uuid,
        choice_id: Uuid,
        session_id: Uuid,
        unlock: &CommunityReviewUnlock,
    ) -> Value {
        let _serial = self.serialise();
        let group = group_id.to_string();
        let key = sidecar_key(&session_id.to_string(), unlock);
        let mut state = self.read_state();
        let Some(mut persisted) = state.sessions.get(&key).cloned() else {
            return action_outcome("refused", Some("action-refused"));
        };
        // Before validation: a resolved group's older drawers are tombstoned,
        // so the group no longer validates.
        if persisted.resolved_group_ids.contains(&group) {
            return action_outcome("alreadyApplied", None);
        }
        let Some(drawers) = self.admitted_drawers(unlock) else {
            return action_outcome("failed", Some("unexpected-failure"));
        };
        let inputs: Vec<DrawerInput> = drawers.iter().map(drawer_input).collect();
        let Some(validated) = find_validated_group(&group, &choice_id.to_string(), &drawers, &inputs, &persisted) else {
            return action_outcome("refused", Some("action-refused"));
        };
        if fingerprint(&drawers, |d| !d.added_by.starts_with("system:")) != persisted.source_estate_state {
            return action_outcome("staleSession", None);
        }
        let Some(tally) = self.expunge_older(&validated.older_row_ids, unlock) else {
            return action_outcome("failed", Some("unexpected-failure"));
        };
        if let Some(reason) = tally.refusal() {
            return action_outcome("refused", Some(reason));
        }
        persisted.resolved_group_ids.push(group);
        state.sessions.insert(key, persisted);
        if self.write_state(&state).is_err() {
            return action_outcome("failed", Some("unexpected-failure"));
        }
        tally.outcome()
    }

    /// Tombstones each older drawer in turn. An ever-accepted drawer is kept
    /// and the walk goes on; any other failure stops it with `None`.
    fn expunge_older(&self, row_ids: &[String], unlock: &CommunityReviewUnlock) -> Option<ResolutionTally> {
        let now = (self.clock)();
        let mut tally = ResolutionTally::default();
        for row_id in row_ids {
            match self.estate.expunge(row_id, RESOLUTION_REASON, unlock.maximum_sensitivity, unlock.exportable_only, now) {
                Ok(outcome) => {
                    tally.skipped += outcome.skipped_above_unlock + outcome.skipped_not_exportable;
                    // Zero tombstoned: the older drawer itself was outside the
                    // unlock, so it is counted, never named.
                    if outcome.tombstoned_count > 0 {
                        tally.erased += 1;
                        tally.kept_ids.extend(outcome.refused_sibling_ids.iter().map(|id| id.to_lowercase()));
                    }
                }
                Err(ReviewExpungeError::EverAcceptedRefused) => {
                    tally.ever_accepted_kept = true;
                    tally.kept_ids.push(row_id.to_lowercase());
                }
                Err(ReviewExpungeError::Other(_)) => return None,
            }
        }
        Some(tally)
    }
}
