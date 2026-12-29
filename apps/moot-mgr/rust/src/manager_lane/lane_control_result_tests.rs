// codechi:test zit
use super::lane_control_result::LaneControlResult;
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_outcome::ManagerLaneOutcome;

#[test]
fn outcome_serializes_control_states() {
    for (outcome, expected) in [
        (ManagerLaneOutcome::Connected, serde_json::json!({"ok":true,"state":"connected"})),
        (ManagerLaneOutcome::NeedsPassword, serde_json::json!({"ok":true,"state":"needs_password"})),
        (ManagerLaneOutcome::Failed(ManagerLaneError::PasswordWrong), serde_json::json!({"ok":false,"state":"refused","error":"unauthorized"})),
        (ManagerLaneOutcome::Failed(ManagerLaneError::Throttled { retry_after_seconds: Some(30) }), serde_json::json!({"ok":false,"state":"refused","error":"throttled","retryAfterSeconds":30})),
        (ManagerLaneOutcome::Failed(ManagerLaneError::Busy { retry_after_seconds: Some(1) }), serde_json::json!({"ok":false,"state":"refused","error":"busy","retryAfterSeconds":1})),
        (ManagerLaneOutcome::Failed(ManagerLaneError::Busy { retry_after_seconds: None }), serde_json::json!({"ok":false,"state":"refused","error":"busy"})),
    ] {
        assert_eq!(serde_json::to_value(LaneControlResult::from_outcome(&outcome)).unwrap(), expected);
    }
}

#[test]
fn invalid_request_serializes_without_optional_retry() {
    assert_eq!(serde_json::to_value(LaneControlResult::invalid_request()).unwrap(), serde_json::json!({"ok":false,"state":"refused","error":"invalid_request"}));
}
