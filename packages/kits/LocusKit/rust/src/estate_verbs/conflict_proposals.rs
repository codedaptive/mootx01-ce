use crate::error::LocusKitError;
use crate::estate::Estate;

impl Estate {
    /// Revalidate and file a batch of contradiction proposals in one transaction.
    /// The first stale request rolls everything back and returns its input index;
    /// storage faults remain errors. An empty batch opens no transaction.
    pub fn atomic_file_conflict_proposals(
        &self,
        requests: &[crate::drawer_store::AtomicConflictProposalRequest],
        now: i64,
    ) -> Result<crate::drawer_store::AtomicConflictProposalBatchOutcome, LocusKitError> {
        self.store.atomic_file_conflict_proposals(requests, now)
    }

    /// Revalidate and file one contradiction proposal as a one-element batch.
    pub fn atomic_file_conflict_proposal(
        &self,
        request: &crate::drawer_store::AtomicConflictProposalRequest,
        now: i64,
    ) -> Result<crate::drawer_store::AtomicConflictProposalOutcome, LocusKitError> {
        self.store.atomic_file_conflict_proposal(request, now)
    }
}
