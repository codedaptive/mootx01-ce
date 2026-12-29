// glk_derive_branch.rs — the coordinator's derive verbs (from an estate and from
// a branch) and the active-branch quota they enforce.

use crate::coordinator::EstateCoordinator;
use crate::handle::EstateHandle;

use super::{BranchError, BranchId, BranchStatus, EstateBranch, MAX_ACTIVE_BRANCHES};

impl EstateCoordinator {
    /// Count branches currently in `Active` status. Terminal branches have
    /// released their rows and do not count toward the live-memory quota. A
    /// disqualified branch is still `Active` and counts: it holds its rows
    /// until it is discarded.
    fn active_branch_count(&self) -> usize {
        self.branches
            .values()
            .filter(|b| b.status() == BranchStatus::Active)
            .count()
    }

    /// Refuse a new derivation when the active-branch quota is reached.
    fn check_active_branch_quota(&self) -> Result<(), BranchError> {
        let active = self.active_branch_count();
        if active >= MAX_ACTIVE_BRANCHES {
            return Err(BranchError::ActiveBranchQuotaExceeded {
                active,
                maximum: MAX_ACTIVE_BRANCHES,
            });
        }
        Ok(())
    }

    /// Derive a COW branch from the estate addressed by `handle` (lineage
    /// depth 1). Snapshots all current parent rows into a fresh branch estate
    /// and retains the branch in the registry. Returns the new branch's id.
    pub fn glk_derive_branch(
        &mut self,
        name: impl Into<String>,
        handle: &EstateHandle,
        now: i64,
    ) -> Result<BranchId, BranchError> {
        self.check_active_branch_quota()?;
        let parent = self
            .estate_for(handle)
            .map_err(|_| BranchError::EstateNotOpen)?;
        // `.full` snapshot: the rows are re-captured into the branch estate
        // (which requires non-empty content).
        let snapshot_rows = EstateBranch::recall_all_full(parent, now);
        let branch = EstateBranch::build(name.into(), parent.clone(), &snapshot_rows, 1, now, parent.node_store())?;
        let id = branch.branch_id;
        self.branches.insert(id, branch);
        Ok(id)
    }

    /// Derive a child branch from an existing tracked branch (lineage depth
    /// + 1).
    pub fn glk_derive_branch_from_branch(
        &mut self,
        name: impl Into<String>,
        parent_branch_id: BranchId,
        now: i64,
    ) -> Result<BranchId, BranchError> {
        self.check_active_branch_quota()?;
        let parent_branch =
            self.branches
                .get(&parent_branch_id)
                .ok_or(BranchError::NotTracked {
                    branch_id: parent_branch_id,
                })?;
        // `.full` snapshot: re-captured into the child branch estate (requires
        // non-empty content).
        let snapshot_rows = EstateBranch::recall_all_full(parent_branch.branch_estate(), now);
        let parent_estate = parent_branch.branch_estate().clone();
        let depth = parent_branch.lineage_depth + 1;
        let ns = parent_estate.node_store().cloned();
        let branch = EstateBranch::build(name.into(), parent_estate, &snapshot_rows, depth, now, ns.as_ref())?;
        let id = branch.branch_id;
        self.branches.insert(id, branch);
        Ok(id)
    }
}
