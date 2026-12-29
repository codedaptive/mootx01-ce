use locus_kit::drawer_store::FiledConflictProposalOutcome;

/// The answer of `file_selected_conflict_proposal_batch`: the whole batch was
/// filed, or none of it was. Twin of Swift `ConflictProposalBatchOutcome`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConflictProposalBatchOutcome {
    /// One LocusKit result per selection, in input order.
    Filed(Vec<FiledConflictProposalOutcome>),
    /// The first stale selection's zero-based index and its two drawers. The
    /// whole batch rolled back: nothing was filed.
    Stale { index: usize, source_drawer_id: String, target_drawer_id: String },
}

#[cfg(test)]
#[path = "conflict_proposal_batch_outcome_tests.rs"]
mod tests;
