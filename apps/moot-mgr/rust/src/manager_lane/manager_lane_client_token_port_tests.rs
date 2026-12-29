// codechi:test zit
use std::sync::atomic::Ordering;
use super::manager_lane_client_token_tests_support::{client, paths, port, TokenLane};
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_outcome::ManagerLaneOutcome;

#[test]
fn missing_port_clears_old_token_before_returning_to_a() {
    let lane = TokenLane::new(); let port = port(); let client = client(lane.clone(), port.clone());
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    *port.lock().unwrap() = None;
    assert_eq!(client.status(), ManagerLaneOutcome::Failed(ManagerLaneError::LaneNotRunning));
    *port.lock().unwrap() = Some(12345);
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    let records = lane.recorded();
    assert_eq!(paths(&records[3..]), ["/manager/auth/start", "/manager/auth/finish", "/mcp"]);
    assert!(records[3..].iter().all(|r| r.port == 12345 && r.authorization.as_deref() != Some("Bearer token-1")));
}
#[test]
fn failed_connect_on_b_invalidates_token_on_a() {
    let lane = TokenLane::new(); let port = port(); let client = client(lane.clone(), port.clone());
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    lane.block_port.store(23456, Ordering::SeqCst); *port.lock().unwrap() = Some(23456);
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Failed(ManagerLaneError::Unreachable));
    *port.lock().unwrap() = Some(12345);
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    let records = lane.recorded();
    assert_eq!(paths(&records[3..]), ["/manager/auth/start", "/manager/auth/start", "/manager/auth/finish", "/mcp"]);
    assert_eq!(records[3..].iter().map(|r| r.port).collect::<Vec<_>>(), [23456, 12345, 12345, 12345]);
    assert!(records[3..].iter().all(|r| r.authorization.as_deref() != Some("Bearer token-1")));
}
#[test]
fn port_change_verifies_before_using_new_token() {
    let lane = TokenLane::new(); let port = port(); let client = client(lane.clone(), port.clone());
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    *port.lock().unwrap() = Some(23456);
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    let records = lane.recorded();
    assert_eq!(paths(&records[3..]), ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp"]);
    assert!(records[3..].iter().all(|r| r.port == 23456 && r.authorization.as_deref() != Some("Bearer token-1")));
    assert_eq!(records[5].authorization.as_deref(), Some("Bearer token-2"));
    assert_eq!(records[6].authorization.as_deref(), Some("Bearer token-2"));
}
#[test]
fn return_to_old_port_after_failed_exchange_does_not_reuse_old_token() {
    let lane = TokenLane::new(); let port = port(); let client = client(lane.clone(), port.clone());
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    *port.lock().unwrap() = Some(23456); lane.mode.store(2, Ordering::SeqCst);
    assert_eq!(client.status(), ManagerLaneOutcome::Failed(ManagerLaneError::Throttled { retry_after_seconds: Some(1) }));
    *port.lock().unwrap() = Some(12345); lane.mode.store(0, Ordering::SeqCst);
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    let records = lane.recorded();
    assert_eq!(paths(&records[3..]), ["/manager/auth/start", "/manager/auth/finish", "/manager/auth/start", "/manager/auth/finish", "/mcp"]);
    assert!(records[3..].iter().all(|r| r.authorization.as_deref() != Some("Bearer token-1")));
    assert_eq!(records.last().unwrap().authorization.as_deref(), Some("Bearer token-2"));
}
#[test]
fn setup_clears_old_token_even_when_start_is_throttled() {
    let lane = TokenLane::new(); let client = client(lane.clone(), port());
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    lane.mode.store(5, Ordering::SeqCst);
    assert_eq!(client.set_up("code", "secret-password"), ManagerLaneOutcome::Failed(ManagerLaneError::Throttled { retry_after_seconds: Some(30) }));
    lane.mode.store(0, Ordering::SeqCst);
    assert_eq!(client.status(), ManagerLaneOutcome::Connected);
    let records = lane.recorded();
    assert_eq!(paths(&records[3..]), ["/manager/setup", "/manager/auth/start", "/manager/auth/start", "/manager/auth/finish", "/mcp"]);
    assert!(records[3..].iter().all(|r| r.authorization.as_deref() != Some("Bearer token-1")));
    assert_eq!(records.last().unwrap().authorization.as_deref(), Some("Bearer token-2"));
}
