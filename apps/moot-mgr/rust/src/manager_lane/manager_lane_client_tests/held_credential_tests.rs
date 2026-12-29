// codechi:test zit
use super::support::*;

#[test]
fn finish_throttle_on_status_keeps_held_keys() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let client = scripted_client(vec![start(), finish(), ping(), scripted_response(401, br#"{"error":"token_invalid"}"#, None), start(), scripted_response(429, br#"{"error":"throttled"}"#, Some("7")), start(), finish(), ping()], requests.clone());
    assert!(matches!(client.connect("password"), ManagerLaneOutcome::Connected));
    assert!(matches!(client.status(), ManagerLaneOutcome::Failed(ManagerLaneError::Throttled { retry_after_seconds: Some(7) })));
    assert!(matches!(client.status(), ManagerLaneOutcome::Connected));
    assert_eq!(requests.lock().unwrap().iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp", "/manager/auth/start", "/manager/auth/finish", "/manager/auth/start", "/manager/auth/finish", "/mcp"]);
}

#[test]
fn reconnect_after_transport_failure_uses_held_keys() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let finish_second = scripted_response(200, br#"{"serverFinal":"v=tM7tjmAxDTZJ8ioX/i3WC6WXYCxAXg+F75ro9FsKH1E=","token":"session-2"}"#, None);
    let client = scripted_client(vec![start(), finish(), ping(), Err(ManagerLaneTransportError::Io), start(), finish_second, ping()], requests.clone());
    assert!(matches!(client.connect("password"), ManagerLaneOutcome::Connected));
    assert!(matches!(client.status(), ManagerLaneOutcome::Failed(ManagerLaneError::Unreachable)));
    assert!(matches!(client.status(), ManagerLaneOutcome::Connected));
    let requests = requests.lock().unwrap();
    assert_eq!(requests.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp", "/manager/auth/start", "/manager/auth/finish", "/mcp"]);
    assert!(requests[6].1.iter().any(|h| h.0.eq_ignore_ascii_case("authorization") && h.1 == "Bearer session-2"));
}

#[test]
fn refusal_drops_held_credential() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let client = scripted_client(vec![start(), finish(), ping(), scripted_response(401, br#"{"error":"token_invalid"}"#, None), start(), scripted_response(401, br#"{"error":"unauthorized"}"#, None)], requests.clone());
    assert!(matches!(client.connect("password"), ManagerLaneOutcome::Connected));
    assert!(matches!(client.status(), ManagerLaneOutcome::Failed(ManagerLaneError::PasswordWrong)));
    assert!(matches!(client.status(), ManagerLaneOutcome::NeedsPassword));
    assert_eq!(requests.lock().unwrap().len(), 6);
}

#[test]
fn changed_salt_drops_credential_before_finish() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let stale = scripted_response(200, br#"{"exchange":"e","serverFirst":"r=BwcHBwcHBwcHBwcHBwcHBwcHserver,s=CAgICAgICAgICAgICAgICA==,i=600000"}"#, None);
    let client = scripted_client(vec![start(), finish(), ping(), scripted_response(401, br#"{"error":"token_invalid"}"#, None), stale], requests.clone());
    assert!(matches!(client.connect("password"), ManagerLaneOutcome::Connected));
    assert!(matches!(client.status(), ManagerLaneOutcome::Failed(ManagerLaneError::CredentialStale)));
    assert!(matches!(client.status(), ManagerLaneOutcome::NeedsPassword));
    assert_eq!(requests.lock().unwrap().iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp", "/manager/auth/start"]);
}

#[test]
fn finish_throttle_starts_new_exchange_on_next_connect() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let second_start = scripted_response(200, br#"{"exchange":"exchange-2","serverFirst":"r=CAgICAgICAgICAgICAgICAgIserver,s=BwcHBwcHBwcHBwcHBwcHBw==,i=600000"}"#, None);
    let second_finish = scripted_response(200, br#"{"serverFinal":"v=w1udgBSTqGo/SfcMmFAhm9zjsVu2VDYTiduBCDTEprM=","token":"session-2"}"#, None);
    let replies = vec![start(), scripted_response(429, br#"{"error":"throttled"}"#, Some("7")), second_start, second_finish, ping()];
    let nonce = Arc::new(AtomicU8::new(7));
    let client = ManagerLaneClient::new(Box::new(|| Some(12345)), Box::new(ScriptedLane { requests: requests.clone(), replies: Arc::new(Mutex::new(replies.into())) }), Box::new(|_, _, _| Some([42; 32])), Box::new(move |n| vec![nonce.fetch_add(1, Ordering::SeqCst); n]));
    assert!(matches!(client.connect("password"), ManagerLaneOutcome::Failed(ManagerLaneError::Throttled { retry_after_seconds: Some(7) })));
    assert!(matches!(client.connect("password"), ManagerLaneOutcome::Connected));
    let requests = requests.lock().unwrap();
    assert_eq!(requests.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["/manager/auth/start", "/manager/auth/finish", "/manager/auth/start", "/manager/auth/finish", "/mcp"]);
    let bodies: Vec<serde_json::Value> = requests[..4].iter().map(|r| serde_json::from_slice(&r.2).unwrap()).collect();
    assert_eq!(bodies[0]["clientFirst"], "n,,n=,r=BwcHBwcHBwcHBwcHBwcHBwcH");
    assert_eq!(bodies[2]["clientFirst"], "n,,n=,r=CAgICAgICAgICAgICAgICAgI");
    assert_eq!(bodies[1]["exchange"], "exchange-1");
    assert_eq!(bodies[3]["exchange"], "exchange-2");
}
