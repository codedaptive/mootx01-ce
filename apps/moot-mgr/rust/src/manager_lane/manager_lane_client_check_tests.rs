// codechi:test zit
use std::sync::atomic::Ordering;
use super::manager_lane_check::ManagerLaneCheck;
use super::manager_lane_client_token_tests_support::{client, paths, port, TokenLane};
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_outcome::ManagerLaneOutcome;
use super::manager_lane_step::ManagerLaneStep;

#[test]
fn failed_exchange_reports_step() {
    for (mode, error, step) in [
        (2, ManagerLaneError::Throttled { retry_after_seconds: Some(1) }, ManagerLaneStep::Finish),
        (3, ManagerLaneError::BadResponse, ManagerLaneStep::Finish),
        (5, ManagerLaneError::Throttled { retry_after_seconds: Some(30) }, ManagerLaneStep::Start),
        (6, ManagerLaneError::Busy { retry_after_seconds: None }, ManagerLaneStep::Start),
    ] {
        let lane = TokenLane::new();
        let client = client(lane.clone(), port());
        assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
        lane.expire.store(true, Ordering::SeqCst);
        lane.mode.store(mode, Ordering::SeqCst);
        assert_eq!(client.check(), ManagerLaneCheck { outcome: ManagerLaneOutcome::Failed(error), failed_step: Some(step), server_verified: false });
    }
}
#[test]
fn held_token_ping_failure_is_verified() {
    let lane = TokenLane::new();
    let client = client(lane.clone(), port());
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    lane.mode.store(7, Ordering::SeqCst);
    assert_eq!(client.check(), ManagerLaneCheck { outcome: ManagerLaneOutcome::Failed(ManagerLaneError::Unavailable), failed_step: Some(ManagerLaneStep::Ping), server_verified: true });
    lane.mode.store(0, Ordering::SeqCst);
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    let requests = lane.recorded();
    assert_eq!(paths(&requests[4..]), ["/manager/auth/start", "/manager/auth/finish", "/mcp"]);
    assert_eq!(requests.last().unwrap().authorization.as_deref(), Some("Bearer token-2"));
}
#[test]
fn no_credential_has_no_failed_step() {
    let lane = TokenLane::new();
    let client = client(lane.clone(), port());
    assert_eq!(client.check(), ManagerLaneCheck { outcome: ManagerLaneOutcome::NeedsPassword, failed_step: None, server_verified: false });
    assert!(lane.recorded().is_empty());
}
#[test]
fn connected_ping_is_verified() {
    let lane = TokenLane::new();
    let client = client(lane.clone(), port());
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    assert_eq!(client.check(), ManagerLaneCheck { outcome: ManagerLaneOutcome::Connected, failed_step: None, server_verified: true });
}
#[test]
fn held_token_never_appears_in_debug() {
    let lane = TokenLane::new();
    let client = client(lane, port());
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    assert!(!format!("{client:?}").contains("token-1"));
}
