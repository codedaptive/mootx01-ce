use genius_locus_kit::branches::{BranchId, BranchStatus};
use genius_locus_kit::EstateCoordinator;

use super::sorted_distinct_ids::sorted_distinct_ids;
use super::{MigrationDiscardOutcome, MigrationDiscardStatus};

/// Build the outcome list for a discard pass. `winner` is skipped. An id the
/// coordinator does not hold is `Unknown`, and a `Discarded` branch is
/// `AlreadyDiscarded`. Any other branch is discarded, and it reports `Discarded`
/// only when it reads back as `Discarded`. Duplicate ids collapse to one outcome.
/// The result is sorted by the id's text.
pub(super) fn discard_pass(
    coord: &mut EstateCoordinator,
    winner: Option<BranchId>,
    branch_ids: &[BranchId],
    now: i64,
) -> Vec<MigrationDiscardOutcome> {
    let ids = sorted_distinct_ids(branch_ids);

    let mut outcomes = Vec::with_capacity(ids.len());
    for bid in ids {
        let status = if Some(bid) == winner {
            MigrationDiscardStatus::WinnerSkipped
        } else {
            match coord.branch_handle_for(bid).map(|b| b.status()) {
                None => MigrationDiscardStatus::Unknown,
                Some(BranchStatus::Discarded) => MigrationDiscardStatus::AlreadyDiscarded,
                Some(_) => {
                    let discard_ok = coord.glk_discard_branch(bid, now).is_ok();
                    let now_discarded = coord.branch_handle_for(bid).map(|b| b.status())
                        == Some(BranchStatus::Discarded);
                    if discard_ok && now_discarded {
                        MigrationDiscardStatus::Discarded
                    } else {
                        MigrationDiscardStatus::Failed
                    }
                }
            }
        };
        outcomes.push(MigrationDiscardOutcome {
            branch_id: bid,
            status,
        });
    }
    outcomes
}
