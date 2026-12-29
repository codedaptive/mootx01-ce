//! The receipt check of `V2MigrationConfirmationData`.
use uuid::Uuid;

use super::{V2DiscardOutcomeStatus, V2MigrationConfirmationData, V2OrchestrationFailure};

impl V2MigrationConfirmationData {
    /// Reject a lower receipt that merely repeats requested ids, or whose status
    /// disagrees with its winner. A `promoted` receipt must name its winner and a
    /// `discarded` receipt must not. Only a completed discard or a verified
    /// already-discarded state may appear in `discarded_branch_ids`.
    pub fn verify(self) -> Result<Self, V2OrchestrationFailure> {
        let status_matches_winner = matches!(
            (self.status, self.promoted_branch_id),
            ("promoted", Some(_)) | ("discarded", None)
        );
        if !status_matches_winner {
            return Err(V2OrchestrationFailure::UnverifiedCleanup);
        }
        let verified: std::collections::BTreeSet<Uuid> = self.discard_outcomes.iter()
            .filter_map(|outcome| matches!(outcome.status, V2DiscardOutcomeStatus::Discarded | V2DiscardOutcomeStatus::AlreadyDiscarded).then_some(outcome.branch_id))
            .collect();
        let declared: std::collections::BTreeSet<Uuid> = self.discarded_branch_ids.iter().copied().collect();
        if declared == verified { Ok(self) } else { Err(V2OrchestrationFailure::UnverifiedCleanup) }
    }
}
