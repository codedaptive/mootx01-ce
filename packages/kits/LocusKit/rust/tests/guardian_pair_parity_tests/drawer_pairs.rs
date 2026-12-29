// codechi:test zut
//! State raws pinned to the literal set for the three DrawerStore pairs.
//! These checks read State and the test literal, not DrawerStore's own set.

use std::collections::HashSet;
use super::{sorted, state_raws};

#[test]
fn pair_4b_a_drawerstore_mutate_state_raws_match_inline_set() {
    let canonical = state_raws();
    let expected: HashSet<_> = [0, 1, 2, 3, 16, 17, 18, 19, 32, 33].into_iter().collect();
    assert_eq!(canonical, expected, "drawerstore-mutate-state drift: State {:?} != literal {:?}", sorted(&canonical), sorted(&expected));
}

#[test]
fn pair_4b_b_drawerstore_expunge_state_raws_match_inline_set() {
    let canonical = state_raws();
    let expected: HashSet<_> = [0, 1, 2, 3, 16, 17, 18, 19, 32, 33].into_iter().collect();
    assert_eq!(canonical, expected, "drawerstore-expunge-state drift: State {:?} != literal {:?}", sorted(&canonical), sorted(&expected));
}

#[test]
fn pair_4b_c_drawerstore_withdraw_kgfact_raws_match_inline_set() {
    let canonical = state_raws();
    let expected: HashSet<_> = [0, 1, 2, 3, 16, 17, 18, 19, 32, 33].into_iter().collect();
    assert_eq!(canonical, expected, "drawerstore-withdraw-kgfact drift: State {:?} != literal {:?}", sorted(&canonical), sorted(&expected));
}
