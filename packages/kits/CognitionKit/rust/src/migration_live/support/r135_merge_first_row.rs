use genius_locus_kit::branches::{BranchId, BranchStatus};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;

use super::{all_frame, NOW};

/// Cherry-pick the first row of branch `bid` into the parent with
/// `neuron_kit::branch_ops::merge_drawers`. The branch is `Merged` on return.
/// `r115_merge_to_merged` runs a plan and then calls this.
pub(in crate::migration_live) fn r135_merge_first_row(coord: &mut EstateCoordinator, h: EstateHandle, bid: BranchId) {
    let picked = coord
        .branch_handle_for(bid)
        .expect("tracked")
        .recall_with(all_frame(), NOW)
        .into_iter()
        .next()
        .expect("setup: the run leaves a row in the branch")
        .id;
    neuron_kit::branch_ops::merge_drawers(coord, &[picked], bid, &h, NOW)
        .expect("setup: an Active branch with a row merges by id");
    assert_eq!(
        coord.branch_handle_for(bid).expect("tracked").status(),
        BranchStatus::Merged,
        "setup: a merged branch is Merged"
    );
}
