use genius_locus_kit::branches::{BranchId, BranchStatus};
use genius_locus_kit::EstateCoordinator;

use crate::error::{RecipeError, RecipeRunError};

use super::branch_status_name::branch_status_name;
use super::sorted_distinct_ids::sorted_distinct_ids;

/// Refuse a call that would discard a `Won` or `Merged` branch. Both confirmation forms
/// call this before anything is promoted or discarded, so a refusal changes no branch
/// status. The ids are checked in `sorted_distinct_ids` order. The first `Won` or
/// `Merged` id gives `RecipeError::UserConfirmationRequired`, action
/// `discard branch {id} in terminal status {status}`. An id the coordinator does not hold
/// is skipped. `Active` and `Discarded` ids are not refused.
pub(super) fn refuse_terminal_losers(
    coord: &EstateCoordinator,
    ids: &[BranchId],
) -> Result<(), RecipeRunError> {
    for bid in sorted_distinct_ids(ids) {
        let Some(branch) = coord.branch_handle_for(bid) else {
            continue;
        };
        let status = branch.status();
        if matches!(status, BranchStatus::Won | BranchStatus::Merged) {
            return Err(RecipeError::UserConfirmationRequired {
                action: format!(
                    "discard branch {bid} in terminal status {}",
                    branch_status_name(status)
                ),
            }
            .into());
        }
    }
    Ok(())
}
