// codechi:test zut
use super::*;
use std::time::UNIX_EPOCH;

fn at(seconds: u64) -> SystemTime {
    UNIX_EPOCH + Duration::from_secs(seconds)
}

fn token(issued_at: u64, last_used: u64) -> LiveToken {
    LiveToken { hash: [0; 32], issued_at: at(issued_at), last_used: at(last_used) }
}

#[test]
fn idle_bound_is_1800_seconds_inclusive() {
    assert!(token(1000, 1000).is_live(at(2800)));
    assert!(!token(1000, 1000).is_live(at(2801)));
}

#[test]
fn lifetime_bound_is_43200_seconds_inclusive() {
    assert!(token(1000, 44_000).is_live(at(44_200)));
    assert!(!token(1000, 44_000).is_live(at(44_201)));
}

#[test]
fn a_clock_moved_back_keeps_the_token() {
    assert!(token(1000, 1000).is_live(at(500)));
}
