// glk_merge_drawers.rs — the coordinator's merge verb: cherry-picked branch rows
// into the parent, behind the same guards as promote.

use crate::coordinator::EstateCoordinator;
use crate::handle::EstateHandle;

use super::{BranchError, BranchId, BranchStatus, MergeReport};

impl EstateCoordinator {
    /// Cherry-pick specific branch rows into the estate addressed by
    /// `handle`, transitioning the branch to `Merged`. Same guards as
    /// `glk_promote_branch`.
    pub fn glk_merge_drawers(
        &mut self,
        drawer_ids: &[String],
        branch_id: BranchId,
        handle: &EstateHandle,
        now: i64,
    ) -> Result<MergeReport, BranchError> {
        let target_uuid = self
            .estate_for(handle)
            .map_err(|_| BranchError::EstateNotOpen)?
            .estate_uuid();
        let branch = self
            .branches
            .get_mut(&branch_id)
            .ok_or(BranchError::NotTracked { branch_id })?;
        // Lifecycle guard: same invariant as glk_promote_branch — terminal
        // branches (won/merged/discarded) are read-only history and cannot
        // cherry-pick content into the parent.
        if branch.status() != BranchStatus::Active {
            return Err(BranchError::NotActive { branch_id, status: branch.status() });
        }
        // Disqualification guard, same order as glk_promote_branch.
        if let Some(reason) = branch.disqualification_reason() {
            return Err(BranchError::Disqualified { branch_id, reason: reason.to_owned() });
        }
        if branch.parent_estate_uuid() != target_uuid {
            return Err(BranchError::PromotionTargetMismatch { branch_id });
        }
        branch.merge_drawers(drawer_ids, now)
    }
}
