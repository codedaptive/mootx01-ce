//! A multi-part JSON seed import across many wings holds no write transaction
//! open past the import hold bound. The result is a measured time compared with
//! a target, so this is a validation test.

use std::time::Duration;

use crate::import_hold_probe::import_two_parts_over_the_window;

/// The longest any one import write transaction may stay open: 10 s, the
/// validation bound S-474 sets for B-10's hold (VAULTKIT_SPEC).
const HOLD_BOUND: Duration = Duration::from_secs(10);

#[test]
fn multi_part_import_over_many_wings_holds_no_transaction_past_the_bound() {
    let holds = import_two_parts_over_the_window();
    let most = *holds.most_rows.lock().unwrap();
    assert!(most > 0, "the timing storage saw the drawer inserts");
    let longest = *holds.longest.lock().unwrap();
    assert!(longest < HOLD_BOUND, "the longest transaction was open {longest:?}, bound {HOLD_BOUND:?}");
}
