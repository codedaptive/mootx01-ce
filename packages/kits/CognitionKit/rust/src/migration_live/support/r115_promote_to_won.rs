use genius_locus_kit::branches::{BranchId, BranchStatus};
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;

use super::{branch_of, run_plan, NOW};
use crate::migration_live::confirm_migration_promotion_by_id;

/// Run `name` over `entries`, promote it by id so it reaches `Won`, and return its id.
pub(in crate::migration_live) fn r115_promote_to_won(
    coord: &mut EstateCoordinator,
    h: EstateHandle,
    name: &str,
    entries: &[(&str, &str)],
) -> BranchId {
    let report = run_plan(coord, h, name, entries);
    let bid = branch_of(&report, name);
    confirm_migration_promotion_by_id(coord, bid, &[], &h, NOW)
        .expect("setup: a clean plan promotes by id");
    assert_eq!(
        coord.branch_handle_for(bid).expect("tracked").status(),
        BranchStatus::Won,
        "setup: a promoted branch is Won"
    );
    bid
}
