use genius_locus_kit::branches::{BranchId, BranchStatus};
use genius_locus_kit::EstateCoordinator;

use crate::error::{RecipeError, RecipeRunError};

use super::branch_status_name::branch_status_name;
use super::discard_pass::discard_pass;
use super::sorted_distinct_ids::sorted_distinct_ids;
use super::MigrationDiscardOutcome;

/// Discard the named branches after an explicit confirmation (spec B-3, I-4). This
/// is the only path that discards a branch the run left `Active`. The caller names
/// each branch, and only a disqualified branch can be discarded here.
///
/// Every distinct id is validated before any branch is discarded. A refusal leaves
/// every branch unchanged. The ids are checked in sorted id-text order, and the first
/// refused id in that order is the one named. A refusal is
/// `RecipeError::UserConfirmationRequired`, with one of these actions:
///   - an id the coordinator does not hold: `discard unknown branch {id}`
///   - an `Active` branch with no disqualification marker:
///     `discard branch {id} that is not disqualified`
///   - a `Won` or `Merged` branch: `discard branch {id} in terminal status {status}`
///
/// `{id}` is the lowercase hyphenated branch id. `{status}` is the lowercase status
/// name, `won` or `merged`.
///
/// A disqualified `Active` branch is discarded and its marker is cleared. A branch
/// that is already `Discarded` reports `AlreadyDiscarded`, so a repeat call is safe.
///
/// Returns one outcome per distinct id, sorted by the id's text.
pub fn confirm_migration_discard(
    coord: &mut EstateCoordinator,
    branch_ids: &[BranchId],
    now: i64,
) -> Result<Vec<MigrationDiscardOutcome>, RecipeRunError> {
    // Distinct ids in sorted id-text order, so the first refused id in that order is named.
    let distinct = sorted_distinct_ids(branch_ids);

    for &bid in &distinct {
        let Some(branch) = coord.branch_handle_for(bid) else {
            return Err(RecipeError::UserConfirmationRequired {
                action: format!("discard unknown branch {bid}"),
            }
            .into());
        };
        match branch.status() {
            BranchStatus::Active if !branch.is_disqualified() => {
                return Err(RecipeError::UserConfirmationRequired {
                    action: format!("discard branch {bid} that is not disqualified"),
                }
                .into());
            }
            BranchStatus::Active | BranchStatus::Discarded => {}
            other => {
                return Err(RecipeError::UserConfirmationRequired {
                    action: format!(
                        "discard branch {bid} in terminal status {}",
                        branch_status_name(other)
                    ),
                }
                .into());
            }
        }
    }

    Ok(discard_pass(coord, None, &distinct, now))
}
