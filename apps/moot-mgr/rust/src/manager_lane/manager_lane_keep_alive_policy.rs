//! The keep-alive's limits (S-555 item 5, S-572 item 1; MOOT_MGR_SPEC §14, §17.1): which
//! step follows each check, automatic or a user's lane verb, and each lane outcome.

use super::manager_lane_check::ManagerLaneCheck;
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_keep_alive_step::ManagerLaneKeepAliveStep;
use super::manager_lane_outcome::ManagerLaneOutcome;
use super::manager_lane_step::ManagerLaneStep;

/// The namespace for the policy; it has no values.
pub(crate) enum ManagerLaneKeepAlivePolicy {}

impl ManagerLaneKeepAlivePolicy {
    /// The check cadence: MOOT_MGR_SPEC §17 feature 1, "every 5 s".
    pub(crate) const INTERVAL_SECONDS: u64 = 5;

    /// The step after a check, automatic or a user's lane verb. A `finish` that failed before the server
    /// signature checked stops, whatever its code (a 429, a malformed 200, a refusal): that
    /// listener has not proved itself and has had its one proof (S-555 item 5, S-572 item 1,
    /// MOOT_MGR_SPEC §17.1). Anything else follows the outcome's rule, `next`.
    pub(crate) fn next_after_check(check: &ManagerLaneCheck) -> ManagerLaneKeepAliveStep {
        if check.failed_step == Some(ManagerLaneStep::Finish) && !check.server_verified {
            return ManagerLaneKeepAliveStep::Stop;
        }
        Self::next(&check.outcome)
    }

    /// The step after the outcome of a check that is not an unverified `finish` failure:
    /// - `daemon_not_verified` stops: a listener that failed to prove itself gets at most
    ///   one proof per exchange (§17.1), and only the user's next verb sends another.
    /// - `throttled` and `busy` wait the daemon's `retryAfterSeconds` (§14), and never less
    ///   than the interval; an absent or negative delay counts as the interval.
    /// - Everything else waits the interval. With no credential the check sends nothing,
    ///   and a daemon that is down is checked again, so the page shows it coming back.
    ///
    /// An unverified `finish` failure with another code (a 429, say) never reaches this rule:
    /// `next_after_check` stops first, for a user verb's check as for an automatic one.
    pub(crate) fn next(outcome: &ManagerLaneOutcome) -> ManagerLaneKeepAliveStep {
        match outcome {
            ManagerLaneOutcome::Failed(ManagerLaneError::DaemonNotVerified) => ManagerLaneKeepAliveStep::Stop,
            ManagerLaneOutcome::Failed(
                ManagerLaneError::Throttled { retry_after_seconds } | ManagerLaneError::Busy { retry_after_seconds },
            ) => {
                let retry = retry_after_seconds.and_then(|retry| u64::try_from(retry).ok());
                ManagerLaneKeepAliveStep::Wait { seconds: retry.map_or(Self::INTERVAL_SECONDS, |retry| retry.max(Self::INTERVAL_SECONDS)) }
            }
            _ => ManagerLaneKeepAliveStep::Wait { seconds: Self::INTERVAL_SECONDS },
        }
    }
}
