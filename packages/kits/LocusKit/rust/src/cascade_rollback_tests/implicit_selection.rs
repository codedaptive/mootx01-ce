// codechi:test zut
use super::test_support::*;

#[test]
fn implicit_selection_picks_newest_filed_at() {
    run_backends(|sqlite| assert_implicit_order(sqlite, false));
}
#[test]
fn implicit_selection_breaks_filed_at_tie_by_id() {
    run_backends(|sqlite| assert_implicit_order(sqlite, true));
}
