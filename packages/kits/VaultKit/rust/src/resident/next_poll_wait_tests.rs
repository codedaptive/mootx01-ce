// codechi:test zit
use std::time::Duration;

use crate::resident::next_poll_wait::next_poll_wait;
use crate::resident::poll_wait::PollWait;

const HOUR: Duration = Duration::from_secs(3600);

#[test]
fn a_run_no_longer_current_stops_even_when_the_interval_elapsed() {
    assert_eq!(next_poll_wait(HOUR, Some(HOUR), false), PollWait::Stop);
    assert_eq!(next_poll_wait(Duration::ZERO, Some(Duration::ZERO), false), PollWait::Stop);
    assert_eq!(next_poll_wait(HOUR, None, false), PollWait::Stop);
}

#[test]
fn a_zero_interval_elapses_at_once() {
    assert_eq!(next_poll_wait(Duration::ZERO, Some(Duration::ZERO), true), PollWait::Elapsed);
}

#[test]
fn an_interval_reached_or_passed_elapses() {
    assert_eq!(next_poll_wait(HOUR, Some(HOUR), true), PollWait::Elapsed);
    assert_eq!(next_poll_wait(HOUR, Some(Duration::from_secs(3601)), true), PollWait::Elapsed);
}

#[test]
fn a_partial_interval_waits_the_rest() {
    assert_eq!(next_poll_wait(HOUR, Some(Duration::from_secs(600)), true), PollWait::Wait(Duration::from_secs(3000)));
    assert_eq!(next_poll_wait(HOUR, Some(Duration::ZERO), true), PollWait::Wait(HOUR));
    assert_eq!(
        next_poll_wait(Duration::from_millis(1500), Some(Duration::from_millis(1499)), true),
        PollWait::Wait(Duration::from_millis(1))
    );
}

#[test]
fn a_wait_with_no_deadline_never_elapses() {
    assert_eq!(next_poll_wait(HOUR, None, true), PollWait::Wait(HOUR));
    assert_eq!(next_poll_wait(Duration::MAX, None, true), PollWait::Wait(Duration::MAX));
}
