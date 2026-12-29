// codechi:test zit
use super::support::*;

fn assert_token_refusal_keeps_keys(code: &'static str, mode: u8, expected: &[&str]) {
    use crate::manager_lane::manager_lane_client_token_tests_support::{client, paths, port, TokenLane};
    let lane = TokenLane::new();
    let client = client(lane.clone(), port());
    assert!(matches!(client.connect("password"), ManagerLaneOutcome::Connected));
    lane.mode.store(mode, Ordering::SeqCst);
    assert!(matches!(client.status(), ManagerLaneOutcome::Failed(ManagerLaneError::Refused { status: 401, code: Some(actual) }) if actual == code));
    assert_eq!(paths(&lane.recorded()[3..]), expected);
    lane.mode.store(0, Ordering::SeqCst);
    let before = lane.recorded().len();
    assert!(matches!(client.status(), ManagerLaneOutcome::Connected));
    if mode == 11 {
        let recovery = lane.recorded();
        assert_eq!(paths(&recovery[before..]), ["/manager/auth/start", "/manager/auth/finish", "/mcp"]);
        assert_eq!(recovery.last().unwrap().authorization.as_deref(), Some("Bearer token-2"));
    }
}

#[test]
fn invalid_token_after_verified_exchange_does_not_retry_and_keeps_keys() {
    assert_token_refusal_keeps_keys("token_invalid", 8, &["/mcp", "/manager/auth/start", "/manager/auth/finish", "/mcp"]);
}

#[test]
fn required_token_after_verified_exchange_does_not_retry_and_keeps_keys() {
    assert_token_refusal_keeps_keys("token_required", 11, &["/mcp"]);
}

#[test]
fn bad_signature_on_status_sends_no_authorization_and_keeps_keys() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let client = scripted_client(vec![start(), finish(), ping(), scripted_response(401, br#"{"error":"token_invalid"}"#, None), start(), scripted_response(200, br#"{"serverFinal":"v=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=","token":"unsafe"}"#, None), start(), finish(), ping()], requests.clone());
    assert!(matches!(client.connect("password"), ManagerLaneOutcome::Connected));
    assert!(matches!(client.status(), ManagerLaneOutcome::Failed(ManagerLaneError::DaemonNotVerified)));
    {
        let requests = requests.lock().unwrap();
        assert_eq!(requests[3..].iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["/mcp", "/manager/auth/start", "/manager/auth/finish"]);
        assert!(requests[3].1.iter().any(|h| h.0.eq_ignore_ascii_case("authorization") && h.1 == "Bearer session-1"));
        assert!(requests[4..].iter().all(|r| r.1.iter().all(|h| !h.0.eq_ignore_ascii_case("authorization"))));
    }
    assert!(matches!(client.status(), ManagerLaneOutcome::Connected));
}

#[test]
fn throttle_carries_retry_after_and_keeps_credential() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let client = scripted_client(vec![start(), finish(), ping(), scripted_response(429, br#"{"error":"throttled"}"#, Some("30")), start(), finish_second(), ping()], requests.clone());
    assert!(matches!(client.connect("password"), ManagerLaneOutcome::Connected));
    assert!(matches!(client.status(), ManagerLaneOutcome::Failed(ManagerLaneError::Throttled { retry_after_seconds: Some(30) })));
    assert!(matches!(client.status(), ManagerLaneOutcome::Connected));
    let requests = requests.lock().unwrap();
    assert_eq!(requests.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp", "/manager/auth/start", "/manager/auth/finish", "/mcp"]);
    assert!(requests[6].1.iter().any(|h| h.0.eq_ignore_ascii_case("authorization") && h.1 == "Bearer session-2"));
}

#[test]
fn busy_carries_retry_after_and_keeps_credential() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let client = scripted_client(vec![start(), finish(), ping(), scripted_response(503, br#"{"error":"busy"}"#, Some("1")), start(), finish_second(), ping()], requests.clone());
    assert!(matches!(client.connect("password"), ManagerLaneOutcome::Connected));
    assert!(matches!(client.status(), ManagerLaneOutcome::Failed(ManagerLaneError::Busy { retry_after_seconds: Some(1) })));
    assert!(matches!(client.status(), ManagerLaneOutcome::Connected));
    let requests = requests.lock().unwrap();
    assert_eq!(requests.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp", "/manager/auth/start", "/manager/auth/finish", "/mcp"]);
    assert!(requests[6].1.iter().any(|h| h.0.eq_ignore_ascii_case("authorization") && h.1 == "Bearer session-2"));
}
