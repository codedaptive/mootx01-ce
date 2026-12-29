use locus_kit::drawer_store::AtomicConflictProposalBatchOutcome;

use super::{
    remap, ConflictProposalBatchOutcome, EstateCoordinator, EstateHandle, SelectedConflictProposal,
    VerbDispatchError,
};

impl EstateCoordinator {
    /// File explicitly selected contradiction candidates in one serializable
    /// transaction, all or nothing: either every selection is filed, or the
    /// first stale selection is named and nothing is filed. A pair repeated
    /// later in the batch answers `Existing` with the tunnel filed earlier in
    /// the same batch (read-your-writes). Storage faults are errors, not
    /// stale outcomes. `now` (epoch milliseconds) stamps the created edges.
    /// This is the only filing entry for selections, separate from the all-candidate
    /// sweep `propose_conflict_tunnels`, whose cached state is not safe for ARIA replay.
    /// Twin of Swift `fileSelectedConflictProposalBatch`.
    pub fn file_selected_conflict_proposal_batch(
        &self,
        handle: &EstateHandle,
        selected: &[SelectedConflictProposal],
        now: i64,
    ) -> Result<ConflictProposalBatchOutcome, VerbDispatchError> {
        let estate = self.estate_for_verb(handle)?;
        let requests: Vec<_> = selected.iter().map(SelectedConflictProposal::atomic_request).collect();
        let outcome = estate
            .atomic_file_conflict_proposals(&requests, now)
            .map_err(|error| VerbDispatchError::from(remap("fileSelectedConflictProposalBatch", "", error)))?;
        Ok(match outcome {
            AtomicConflictProposalBatchOutcome::Filed(filed) => ConflictProposalBatchOutcome::Filed(filed),
            AtomicConflictProposalBatchOutcome::Stale { index } => ConflictProposalBatchOutcome::Stale {
                index,
                source_drawer_id: selected[index].source_drawer_id.clone(),
                target_drawer_id: selected[index].target_drawer_id.clone(),
            },
        })
    }
}
