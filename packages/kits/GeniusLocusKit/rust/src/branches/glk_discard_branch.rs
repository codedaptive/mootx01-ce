// glk_discard_branch.rs — the coordinator's discard verb.

use crate::coordinator::EstateCoordinator;

use super::{BranchError, BranchId};

impl EstateCoordinator {
    /// Discard a tracked branch (status -> `Discarded`), clear any disqualification
    /// marker and release its heavy row store. The status shell is retained so a
    /// later promote or merge is refused as `NotActive` (CognitionKit C-5). Discard
    /// is the only exit from the disqualified state, since promote and merge both
    /// refuse a disqualified branch.
    pub fn glk_discard_branch(
        &mut self,
        branch_id: BranchId,
        now: i64,
    ) -> Result<(), BranchError> {
        let branch = self
            .branches
            .get_mut(&branch_id)
            .ok_or(BranchError::NotTracked { branch_id })?;
        branch.set_discarded(now);
        Ok(())
    }
}
