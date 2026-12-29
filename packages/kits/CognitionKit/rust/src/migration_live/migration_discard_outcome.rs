use genius_locus_kit::branches::BranchId;

use super::MigrationDiscardStatus;

/// One branch id's discard outcome.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MigrationDiscardOutcome {
    /// The branch id, as the caller gave it.
    pub branch_id: BranchId,
    /// What happened to this branch.
    pub status: MigrationDiscardStatus,
}
