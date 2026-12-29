// codechi:test zut
use super::*;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn first_four_failures_do_not_lock() {
    let mut throttle = ManagerLaneThrottle::default();
    let now = UNIX_EPOCH + Duration::from_secs(1000);
    for _ in 0..4 {
        throttle.record_failure(now);
        assert_eq!(throttle.retry_after(now), None);
    }
}

#[test]
fn lockouts_double_and_cap() {
    let mut throttle = ManagerLaneThrottle::default();
    let mut now = UNIX_EPOCH + Duration::from_secs(1000);
    for _ in 0..4 { throttle.record_failure(now); }
    for seconds in [30, 60, 120, 240, 480, 900, 900] {
        throttle.record_failure(now);
        assert_eq!(throttle.retry_after(now), Some(Duration::from_secs(seconds)));
        now += Duration::from_secs(seconds);
        assert_eq!(throttle.retry_after(now), None);
    }
}

#[test]
fn retry_after_counts_down_and_expires() {
    let mut throttle = ManagerLaneThrottle::default();
    let now = UNIX_EPOCH + Duration::from_secs(1000);
    for _ in 0..5 { throttle.record_failure(now); }
    assert_eq!(throttle.retry_after(now + Duration::from_millis(12_500)), Some(Duration::from_millis(17_500)));
    assert_eq!(throttle.retry_after(now + Duration::from_secs(30)), None);
    assert_eq!(throttle.retry_after(now + Duration::from_secs(31)), None);
}

#[test]
fn success_resets_failure_count_and_lockout() {
    let mut throttle = ManagerLaneThrottle::default();
    let now = UNIX_EPOCH + Duration::from_secs(1000);
    for _ in 0..6 { throttle.record_failure(now); }
    throttle.record_success();
    assert_eq!(throttle.retry_after(now), None);
    for _ in 0..4 {
        throttle.record_failure(now);
        assert_eq!(throttle.retry_after(now), None);
    }
    throttle.record_failure(now);
    assert_eq!(throttle.retry_after(now), Some(Duration::from_secs(30)));
}
