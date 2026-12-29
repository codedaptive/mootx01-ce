// glk_disqualify_branch.rs — the coordinator's disqualify verb, which marks an
// Active branch with a reason.

use crate::coordinator::EstateCoordinator;

use super::{BranchError, BranchId, BranchStatus};

impl EstateCoordinator {
    /// Mark an `Active` branch as disqualified with `reason`. The marker is
    /// orthogonal to status: the branch stays `Active`, keeps its rows, and still
    /// counts toward `MAX_ACTIVE_BRANCHES`. Promote and merge refuse it with
    /// `Disqualified` until it is discarded, and discard clears the marker.
    ///
    /// Refusals, checked in this order:
    /// - an untracked branch: `NotTracked`;
    /// - a branch that is not `Active`: `NotActive`, carrying its current status;
    /// - a reason that is empty after trimming whitespace:
    ///   `EmptyDisqualificationReason` (the branch is left unmarked);
    /// - an already-disqualified branch: `Disqualified`, carrying the ORIGINAL
    ///   reason, which is kept unchanged.
    ///
    /// The reason is stored verbatim, not trimmed.
    pub fn glk_disqualify_branch(
        &mut self,
        branch_id: BranchId,
        reason: &str,
    ) -> Result<(), BranchError> {
        let branch = self
            .branches
            .get_mut(&branch_id)
            .ok_or(BranchError::NotTracked { branch_id })?;
        if branch.status() != BranchStatus::Active {
            return Err(BranchError::NotActive { branch_id, status: branch.status() });
        }
        if reason.trim().is_empty() {
            return Err(BranchError::EmptyDisqualificationReason { branch_id });
        }
        if let Some(existing) = branch.disqualification_reason() {
            return Err(BranchError::Disqualified { branch_id, reason: existing.to_owned() });
        }
        branch.disqualification_reason = Some(reason.to_owned());
        Ok(())
    }
}
