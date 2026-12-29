// codechi:test zit
use super::support::*;

#[test]
fn status_verifies_before_sending_fresh_token() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let client = scripted_client(vec![start(), finish(), ping(), ping()], requests.clone());
    assert!(matches!(client.connect("password"), ManagerLaneOutcome::Connected));
    assert!(matches!(client.status(), ManagerLaneOutcome::Connected));
    let requests = requests.lock().unwrap();
    assert_eq!(requests.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp"]);
    assert!(requests[3].1.iter().any(|h| h.0.eq_ignore_ascii_case("authorization") && h.1 == "Bearer session-1"));
}

#[test]
fn bad_signature_stops_before_ping_and_does_not_hold() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let client = scripted_client(vec![start(), scripted_response(200, br#"{"serverFinal":"v=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=","token":"session-1"}"#, None)], requests.clone());
    assert!(matches!(client.connect("password"), ManagerLaneOutcome::Failed(ManagerLaneError::DaemonNotVerified)));
    assert!(matches!(client.status(), ManagerLaneOutcome::NeedsPassword));
    assert_eq!(requests.lock().unwrap().iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["/manager/auth/start", "/manager/auth/finish"]);
}

#[test]
fn refused_password_is_not_held() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let client = scripted_client(vec![start(), scripted_response(401, br#"{"error":"unauthorized"}"#, None)], requests.clone());
    assert!(matches!(client.connect("wrong"), ManagerLaneOutcome::Failed(ManagerLaneError::PasswordWrong)));
    assert!(matches!(client.status(), ManagerLaneOutcome::NeedsPassword));
    assert_eq!(requests.lock().unwrap().iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["/manager/auth/start", "/manager/auth/finish"]);
}

#[test]
fn finish_transport_failure_does_not_retry() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let client = scripted_client(vec![start(), Err(ManagerLaneTransportError::Io)], requests.clone());
    assert!(matches!(client.connect("password"), ManagerLaneOutcome::Failed(ManagerLaneError::Unreachable)));
    assert_eq!(requests.lock().unwrap().iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["/manager/auth/start", "/manager/auth/finish"]);
}

#[test]
fn weak_verifier_stops_before_finish() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let client = scripted_client(vec![scripted_response(200, br#"{"exchange":"e","serverFirst":"r=BwcHBwcHBwcHBwcHBwcHBwcHserver,s=BwcHBwcHBwcHBwcHBwcHBw==,i=4096"}"#, None)], requests.clone());
    assert!(matches!(client.connect("password"), ManagerLaneOutcome::Failed(ManagerLaneError::WeakVerifier)));
    assert_eq!(requests.lock().unwrap().iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["/manager/auth/start"]);
}

#[test]
fn connect_ping_transport_failure_does_not_hold_credential() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let client = scripted_client(vec![start(), finish(), Err(ManagerLaneTransportError::Io)], requests.clone());
    assert!(matches!(client.connect("password"), ManagerLaneOutcome::Failed(ManagerLaneError::Unreachable)));
    assert!(matches!(client.status(), ManagerLaneOutcome::NeedsPassword));
    assert_eq!(requests.lock().unwrap().iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["/manager/auth/start", "/manager/auth/finish", "/mcp"]);
}

#[test]
fn connect_ping_unavailable_does_not_hold_credential() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let client = scripted_client(vec![start(), finish(), scripted_response(503, br#"{"error":"unavailable"}"#, None)], requests.clone());
    assert!(matches!(client.connect("password"), ManagerLaneOutcome::Failed(ManagerLaneError::Unavailable)));
    assert!(matches!(client.status(), ManagerLaneOutcome::NeedsPassword));
    assert_eq!(requests.lock().unwrap().len(), 3);
}
