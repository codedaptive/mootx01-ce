//! The lane's iteration policy (S-527 item 1; MOOTX01_CLI_INTERFACE §5.6).

use super::manager_lane_error::ManagerLaneError;
use super::scram_constants::ITERATIONS;
use super::server_first::ServerFirst;

/// Refuse any count but the lane's own, before any proof exists. A lower count is a weaker
/// verifier; the lane has no other count, so a higher one is refused too.
pub(crate) fn check_policy(server_first: &ServerFirst) -> Result<(), ManagerLaneError> {
    if server_first.iterations == u64::from(ITERATIONS) {
        Ok(())
    } else {
        Err(ManagerLaneError::WeakVerifier)
    }
}
