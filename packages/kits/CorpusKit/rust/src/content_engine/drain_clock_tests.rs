// codechi:test zut
// Contract tests for epoch-millisecond conversion.

use super::epoch_millis;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn epoch_millis_after_epoch() {
    assert_eq!(epoch_millis(UNIX_EPOCH + Duration::from_millis(1_234_567_891)), 1_234_567_891);
}

#[test]
fn epoch_millis_at_epoch() {
    assert_eq!(epoch_millis(UNIX_EPOCH), 0);
}

#[test]
fn epoch_millis_before_epoch_is_negative() {
    assert_eq!(epoch_millis(UNIX_EPOCH - Duration::from_millis(1_500)), -1_500);
}
