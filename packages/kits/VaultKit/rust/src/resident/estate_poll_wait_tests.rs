// codechi:test zit
use std::time::Duration;

use super::poll_wait::PollWait;
use super::service_state::ServiceState;
use super::estate_poll_wait::estate_poll_wait;

fn state(running: bool, run_token: u64) -> ServiceState {
    let mut state = ServiceState::default();
    state.running = running;
    state.run_token = run_token;
    state
}

#[test]
fn estate_poll_wait_ends_when_stopped() {
    assert_eq!(estate_poll_wait(&state(false, 7), 7, Duration::from_secs(3600), Some(Duration::ZERO)), PollWait::Stop);
}

#[test]
fn estate_poll_wait_ends_when_another_run_replaced_the_token() {
    assert_eq!(estate_poll_wait(&state(true, 8), 7, Duration::from_secs(3600), Some(Duration::ZERO)), PollWait::Stop);
}

#[test]
fn estate_poll_wait_elapses_for_the_current_run() {
    assert_eq!(estate_poll_wait(&state(true, 7), 7, Duration::ZERO, Some(Duration::ZERO)), PollWait::Elapsed);
}
