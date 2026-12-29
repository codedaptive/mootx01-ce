// branch_handle_for.rs — the coordinator's read-only lookup of a tracked branch.

use crate::coordinator::EstateCoordinator;

use super::{BranchId, EstateBranch};

impl EstateCoordinator {
    /// Resolve a tracked branch by id to a read-only handle — the stateless
    /// recovery accessor. `None` when no
    /// branch with that id was minted by this coordinator.
    pub fn branch_handle_for(&self, branch_id: BranchId) -> Option<&EstateBranch> {
        self.branches.get(&branch_id)
    }
}
