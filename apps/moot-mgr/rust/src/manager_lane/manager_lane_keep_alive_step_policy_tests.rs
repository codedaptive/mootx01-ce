// codechi:test zit
use super::manager_lane_check::ManagerLaneCheck;
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_keep_alive_policy::ManagerLaneKeepAlivePolicy;
use super::manager_lane_keep_alive_step::ManagerLaneKeepAliveStep;
use super::manager_lane_outcome::ManagerLaneOutcome;
use super::manager_lane_step::ManagerLaneStep;

#[test]
fn unverified_finish_failure_stops() {
    for error in [ManagerLaneError::Throttled { retry_after_seconds: Some(1) }, ManagerLaneError::BadResponse, ManagerLaneError::Unreachable] {
        let check = ManagerLaneCheck { outcome: ManagerLaneOutcome::Failed(error), failed_step: Some(ManagerLaneStep::Finish), server_verified: false };
        assert_eq!(ManagerLaneKeepAlivePolicy::next_after_check(&check), ManagerLaneKeepAliveStep::Stop);
    }
}
#[test]
fn other_failures_continue() {
    for (error, step, verified, seconds) in [
        (ManagerLaneError::Throttled { retry_after_seconds: Some(30) }, Some(ManagerLaneStep::Start), false, 30),
        (ManagerLaneError::Busy { retry_after_seconds: None }, Some(ManagerLaneStep::Start), false, 5),
        (ManagerLaneError::Unavailable, Some(ManagerLaneStep::Ping), true, 5),
        (ManagerLaneError::LaneNotRunning, None, false, 5),
    ] {
        let check = ManagerLaneCheck { outcome: ManagerLaneOutcome::Failed(error), failed_step: step, server_verified: verified };
        assert_eq!(ManagerLaneKeepAlivePolicy::next_after_check(&check), ManagerLaneKeepAliveStep::Wait { seconds });
    }
}
