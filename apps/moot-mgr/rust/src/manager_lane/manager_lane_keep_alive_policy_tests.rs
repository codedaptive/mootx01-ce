// codechi:test zit
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_keep_alive_policy::ManagerLaneKeepAlivePolicy;
use super::manager_lane_keep_alive_step::ManagerLaneKeepAliveStep;
use super::manager_lane_outcome::ManagerLaneOutcome;

#[test]
fn unverified_stops() {
    assert_eq!(ManagerLaneKeepAlivePolicy::next(&ManagerLaneOutcome::Failed(ManagerLaneError::DaemonNotVerified)), ManagerLaneKeepAliveStep::Stop);
}
#[test]
fn retry_floor() {
    for (error, expected) in [
        (ManagerLaneError::Throttled { retry_after_seconds: Some(30) }, 30),
        (ManagerLaneError::Throttled { retry_after_seconds: Some(2) }, 5),
        (ManagerLaneError::Throttled { retry_after_seconds: None }, 5),
        (ManagerLaneError::Throttled { retry_after_seconds: Some(-2) }, 5),
        (ManagerLaneError::Busy { retry_after_seconds: Some(12) }, 12),
        (ManagerLaneError::Busy { retry_after_seconds: Some(1) }, 5),
        (ManagerLaneError::Busy { retry_after_seconds: None }, 5),
        (ManagerLaneError::Busy { retry_after_seconds: Some(-1) }, 5),
    ] {
        assert_eq!(ManagerLaneKeepAlivePolicy::next(&ManagerLaneOutcome::Failed(error)), ManagerLaneKeepAliveStep::Wait { seconds: expected });
    }
}
#[test]
fn ordinary_outcomes_wait_five() {
    for outcome in [ManagerLaneOutcome::Failed(ManagerLaneError::LaneNotRunning), ManagerLaneOutcome::Failed(ManagerLaneError::Unreachable), ManagerLaneOutcome::NeedsPassword, ManagerLaneOutcome::Connected, ManagerLaneOutcome::Failed(ManagerLaneError::PasswordWrong), ManagerLaneOutcome::Failed(ManagerLaneError::WeakVerifier)] {
        assert_eq!(ManagerLaneKeepAlivePolicy::next(&outcome), ManagerLaneKeepAliveStep::Wait { seconds: 5 });
    }
}
#[test]
fn interval_is_five() {
    assert_eq!(ManagerLaneKeepAlivePolicy::INTERVAL_SECONDS, 5);
}
