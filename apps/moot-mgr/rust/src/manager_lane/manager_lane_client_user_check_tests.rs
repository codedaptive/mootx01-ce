// codechi:test zit
use std::sync::atomic::Ordering;
use super::manager_lane_check::ManagerLaneCheck;
use super::manager_lane_client_token_tests_support::{client, port, TokenLane};
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_outcome::ManagerLaneOutcome;
use super::manager_lane_step::ManagerLaneStep;

#[test]
fn connect_check_reports_last_step_and_verification() {
    for (mode, error, step, verified) in [
        (5, ManagerLaneError::Throttled { retry_after_seconds: Some(30) }, ManagerLaneStep::Start, false),
        (2, ManagerLaneError::Throttled { retry_after_seconds: Some(1) }, ManagerLaneStep::Finish, false),
        (7, ManagerLaneError::Unavailable, ManagerLaneStep::Ping, true),
    ] {
        let lane = TokenLane::new();
        lane.mode.store(mode, Ordering::SeqCst);
        let client = client(lane, port());
        assert_eq!(client.connect_check("password"), ManagerLaneCheck { outcome: ManagerLaneOutcome::Failed(error), failed_step: Some(step), server_verified: verified });
    }
    let lane = TokenLane::new();
    let client = client(lane, port());
    assert_eq!(client.connect_check("password"), ManagerLaneCheck { outcome: ManagerLaneOutcome::Connected, failed_step: None, server_verified: true });
}

#[test]
fn setup_check_excludes_setup_request_and_reports_exchange_steps() {
    for (mode, error, step, verified) in [
        (17, ManagerLaneError::SetupRefused, None, false),
        (5, ManagerLaneError::Throttled { retry_after_seconds: Some(30) }, Some(ManagerLaneStep::Start), false),
        (2, ManagerLaneError::Throttled { retry_after_seconds: Some(1) }, Some(ManagerLaneStep::Finish), false),
        (7, ManagerLaneError::Unavailable, Some(ManagerLaneStep::Ping), true),
    ] {
        let lane = TokenLane::new();
        lane.mode.store(mode, Ordering::SeqCst);
        let client = client(lane, port());
        assert_eq!(client.set_up_check("code", "secret-password"), ManagerLaneCheck { outcome: ManagerLaneOutcome::Failed(error), failed_step: step, server_verified: verified });
    }
    let lane = TokenLane::new();
    let client = client(lane.clone(), port());
    assert_eq!(client.set_up_check("code", "short"), ManagerLaneCheck { outcome: ManagerLaneOutcome::Failed(ManagerLaneError::PasswordTooShort), failed_step: None, server_verified: false });
    assert!(lane.recorded().is_empty());
    assert_eq!(client.set_up_check("code", "secret-password"), ManagerLaneCheck { outcome: ManagerLaneOutcome::Connected, failed_step: None, server_verified: true });
}
