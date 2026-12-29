// codechi:test zit
use super::manager_lane_check::ManagerLaneCheck;
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_outcome::ManagerLaneOutcome;
use super::manager_lane_step::ManagerLaneStep;

#[test]
fn check_from_last_step() {
    for (outcome, step, failed_step, server_verified) in [
        (ManagerLaneOutcome::Failed(ManagerLaneError::Throttled { retry_after_seconds: Some(1) }), Some(ManagerLaneStep::Finish), Some(ManagerLaneStep::Finish), false),
        (ManagerLaneOutcome::Failed(ManagerLaneError::BadResponse), Some(ManagerLaneStep::Ping), Some(ManagerLaneStep::Ping), true),
        (ManagerLaneOutcome::Connected, Some(ManagerLaneStep::Ping), None, true),
        (ManagerLaneOutcome::NeedsPassword, None, None, false),
        (ManagerLaneOutcome::Failed(ManagerLaneError::LaneNotRunning), None, None, false),
    ] {
        assert_eq!(ManagerLaneCheck::from_last_step(outcome.clone(), step), ManagerLaneCheck { outcome, failed_step, server_verified });
    }
}
