//! `estate_poll_wait`: one pass of the estate-poll thread's interval wait.

use std::time::Duration;

use super::next_poll_wait::next_poll_wait;
use super::poll_wait::PollWait;
use super::service_state::ServiceState;

/// One pass of the estate-poll wait for the run `token` over `state`,
/// `elapsed` into `interval` (`None`: no deadline).
pub(super) fn estate_poll_wait(state: &ServiceState, token: u64, interval: Duration, elapsed: Option<Duration>) -> PollWait {
    next_poll_wait(interval, elapsed, state.running && state.run_token == token)
}
