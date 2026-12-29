use genius_locus_kit::branches::BranchId;
use genius_locus_kit::handle::EstateHandle;
use genius_locus_kit::EstateCoordinator;

use super::r115_promote_to_won;

/// Two Won branches, returned as `(lower, higher)` by id text. The two plans use
/// different content, so their promoted rows do not overlap.
pub(in crate::migration_live) fn r115_two_won_sorted(coord: &mut EstateCoordinator, h: EstateHandle) -> (BranchId, BranchId) {
    let w1 = r115_promote_to_won(coord, h, "w1", &[("e1", "alpha")]);
    let w2 = r115_promote_to_won(coord, h, "w2", &[("e2", "beta")]);
    if w1.to_string() < w2.to_string() {
        (w1, w2)
    } else {
        (w2, w1)
    }
}
