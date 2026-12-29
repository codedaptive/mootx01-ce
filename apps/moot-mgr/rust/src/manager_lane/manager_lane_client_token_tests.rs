// codechi:test zit
use std::sync::atomic::Ordering;
use super::manager_lane_client_token_tests_support::{client, paths, port, TokenLane};
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_outcome::ManagerLaneOutcome;

#[test]
fn verified_token_is_reused_for_three_statuses() {
    let lane = TokenLane::new();
    let client = client(lane.clone(), port());
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    for _ in 0..3 { assert_eq!(client.status(), ManagerLaneOutcome::Connected); }
    let records = lane.recorded();
    assert_eq!(paths(&records), ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp", "/mcp", "/mcp"]);
    assert!(records[2..].iter().all(|r| r.authorization.as_deref() == Some("Bearer token-1")));
}
#[test]
fn invalid_held_token_reexchanges_once_and_reuses_new_token() {
    let lane = TokenLane::new();
    let client = client(lane.clone(), port());
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    lane.expire.store(true, Ordering::SeqCst);
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    let records = lane.recorded();
    assert_eq!(paths(&records[3..]), ["/mcp", "/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp"]);
    let auth: Vec<_> = records[3..].iter().filter(|r| r.path == "/mcp").map(|r| r.authorization.as_deref()).collect();
    assert_eq!(auth, [Some("Bearer token-1"), Some("Bearer token-2"), Some("Bearer token-2")]);
}
#[test]
fn failed_finish_never_holds_token() {
    for (mode, error, token) in [(1, ManagerLaneError::DaemonNotVerified, "Bearer token-3"), (2, ManagerLaneError::Throttled { retry_after_seconds: Some(1) }, "Bearer token-2")] {
        let lane = TokenLane::new();
        let client = client(lane.clone(), port());
        assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
        lane.expire.store(true, Ordering::SeqCst);
        lane.mode.store(mode, Ordering::SeqCst);
        assert_eq!(client.status(), ManagerLaneOutcome::Failed(error));
        lane.mode.store(0, Ordering::SeqCst);
        assert_eq!(client.status(), ManagerLaneOutcome::Connected);
        let records = lane.recorded();
        assert_eq!(paths(&records[3..]), ["/mcp", "/manager/auth/start", "/manager/auth/finish", "/manager/auth/start", "/manager/auth/finish", "/mcp"]);
        assert_eq!(records.last().unwrap().authorization.as_deref(), Some(token));
    }
}
#[test]
fn setup_replaces_held_token() {
    let lane = TokenLane::new();
    let client = client(lane.clone(), port());
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    assert_eq!(client.set_up("code", "secret-password"), ManagerLaneOutcome::Connected);
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    let records = lane.recorded();
    assert_eq!(paths(&records[3..]), ["/manager/setup", "/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp"]);
    assert!(records[6..].iter().all(|r| r.authorization.as_deref() == Some("Bearer token-2")));
}
#[test]
fn rejected_reexchange_drops_credential_and_next_status_sends_nothing() {
    let lane = TokenLane::new();
    let client = client(lane.clone(), port());
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    lane.expire.store(true, Ordering::SeqCst);
    lane.mode.store(4, Ordering::SeqCst);
    assert_eq!(client.status(), ManagerLaneOutcome::Failed(ManagerLaneError::PasswordWrong));
    assert_eq!(client.status(), ManagerLaneOutcome::NeedsPassword);
    assert_eq!(paths(&lane.recorded()), ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp", "/manager/auth/start", "/manager/auth/finish"]);
}
#[test]
fn fresh_token_invalid_does_not_retry() {
    let lane = TokenLane::new();
    let client = client(lane.clone(), port());
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    lane.mode.store(8, Ordering::SeqCst);
    assert_eq!(client.status(), ManagerLaneOutcome::Failed(ManagerLaneError::Refused { status: 401, code: Some("token_invalid".into()) }));
    assert_eq!(paths(&lane.recorded()[3..]), ["/mcp", "/manager/auth/start", "/manager/auth/finish", "/mcp"]);
    lane.mode.store(0, Ordering::SeqCst);
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    assert_eq!(paths(&lane.recorded()[7..]), ["/manager/auth/start", "/manager/auth/finish", "/mcp"]);
}
