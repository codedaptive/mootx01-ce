// codechi:test zut
use super::deadline_remaining;
use std::time::Duration;

#[test]
fn remaining_time_is_fifteen_seconds_less_elapsed_saturating_at_zero() {
    for (elapsed, expected) in [(0, 15), (4, 11), (15, 0), (20, 0)] {
        assert_eq!(deadline_remaining(Duration::from_secs(elapsed)), Duration::from_secs(expected));
    }
}
