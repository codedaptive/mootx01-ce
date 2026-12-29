use locus_kit::drawer_store::AtomicConflictProposalRequest;

use super::SelectedConflictProposal;

impl SelectedConflictProposal {
    /// The LocusKit filing request for this selection, judged by the decline
    /// matrix the hunt uses.
    pub(super) fn atomic_request(&self) -> AtomicConflictProposalRequest {
        AtomicConflictProposalRequest {
            source_drawer_id: self.source_drawer_id.clone(),
            target_drawer_id: self.target_drawer_id.clone(),
            pair_key: self.pair_key.clone(),
            tier: self.tier,
            renewal_identity: self.renewal_identity.clone(),
            label: self.label.clone(),
            replay_identity: self.replay_identity.clone(),
            source_digest: self.source_digest.clone(),
            evidence_digest: self.evidence_digest.clone(),
            decline_suppresses: crate::brain::conflict_projection_sweep::decline_matrix_suppresses,
        }
    }
}

#[cfg(test)]
#[path = "selected_conflict_proposal_request_tests.rs"]
mod tests;
