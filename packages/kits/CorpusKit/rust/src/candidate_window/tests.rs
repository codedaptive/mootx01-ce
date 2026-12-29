// codechi:test zut
use super::*;

#[test]
fn candidate_window_saturates_at_usize_max() {
    assert_eq!(initial(10, 32), 40);
    assert_eq!(initial(5, 32), 32);
    assert_eq!(initial(3, 0), 12);
    assert_eq!(initial(4_611_686_018_427_387_903, 0), 18_446_744_073_709_551_612);
    assert_eq!(initial(4_611_686_018_427_387_904, 0), 18_446_744_073_709_551_615);
    assert_eq!(initial(usize::MAX, 32), 18_446_744_073_709_551_615);
}

#[test]
fn candidate_window_doubling_refuses_overflow() {
    assert_eq!(doubled(40), Some(80));
    assert_eq!(doubled(9_223_372_036_854_775_807), Some(18_446_744_073_709_551_614));
    assert_eq!(doubled(9_223_372_036_854_775_808), None);
    assert_eq!(doubled(usize::MAX), None);
}
