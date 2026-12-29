use genius_locus_kit::branches::BranchId;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;

use super::{branch_of, r135_merge_first_row, run_plan};

/// Run `name` over `entries`, merge one of its branch rows into the parent with
/// `r135_merge_first_row`, and return the branch id. The branch is `Merged` on return.
pub(in crate::migration_live) fn r115_merge_to_merged(
    coord: &mut EstateCoordinator,
    h: EstateHandle,
    name: &str,
    entries: &[(&str, &str)],
) -> BranchId {
    let report = run_plan(coord, h, name, entries);
    let bid = branch_of(&report, name);
    r135_merge_first_row(coord, h, bid);
    bid
}
