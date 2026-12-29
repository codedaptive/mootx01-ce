// codechi:test zit
use super::support::*;

#[test]
fn setup_and_status_verifies_before_using_fresh_token() {
    let requests = Arc::new(Mutex::new(Vec::new()));
    let client = scripted_client(vec![scripted_response(204, b"", None), start(), finish(), ping(), ping()], requests.clone());
    assert!(matches!(client.set_up("setup-code", "secret-password"), ManagerLaneOutcome::Connected));
    assert!(matches!(client.status(), ManagerLaneOutcome::Connected));
    let requests = requests.lock().unwrap();
    assert_eq!(requests.iter().map(|r| r.0.as_str()).collect::<Vec<_>>(), ["/manager/setup", "/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp"]);
    let setup: serde_json::Value = serde_json::from_slice(&requests[0].2).unwrap();
    assert_eq!(setup, serde_json::json!({"code":"setup-code","salt":"BwcHBwcHBwcHBwcHBwcHBw==","iterations":600000,"storedKey":"dMgWToa/8IwArX216j4HsqaFvlkqctAkBkRzxp/esWA=","serverKey":"e4tS0uEV5QTmhi9JcSQilgF4xwhsSAXt9gcPxgxBFh0="}));
    let raw = String::from_utf8_lossy(&requests[0].2);
    for secret in ["secret-password", "wgqQq2CgJj0ozGv2FJnPyKhgyX4lrTGnSArsNtllapc=", "KioqKioqKioqKioqKioqKioqKioqKioqKioqKioqKio="] { assert!(!raw.contains(secret)); }
    assert!(requests.iter().all(|r| r.1.iter().all(|h| !h.0.eq_ignore_ascii_case("origin"))));
    assert!(requests[3].1.iter().any(|h| h.0.eq_ignore_ascii_case("authorization") && h.1 == "Bearer session-1"));
    assert!(requests[4].1.iter().any(|h| h.0.eq_ignore_ascii_case("authorization") && h.1 == "Bearer session-1"));
}

#[test]
fn passwords_are_nfc_for_setup_and_connect() {
    let inputs = Arc::new(Mutex::new(Vec::new()));
    let mut bodies = Vec::new();
    for (setup, password) in [(true, "éabcdefghijk"), (true, "e\u{301}abcdefghijk"), (false, "éabcdefghijk"), (false, "e\u{301}abcdefghijk")] {
        let requests = Arc::new(Mutex::new(Vec::new()));
        let mut replies = vec![];
        if setup { replies.push(scripted_response(204, b"", None)); }
        replies.extend([start(), finish(), ping()]);
        let recorded = inputs.clone();
        let client = ManagerLaneClient::new(Box::new(|| Some(12345)), Box::new(ScriptedLane { requests: requests.clone(), replies: Arc::new(Mutex::new(replies.into())) }), Box::new(move |password, _, _| { recorded.lock().unwrap().push(password.to_string()); Some([42; 32]) }), Box::new(|n| vec![7; n]));
        let outcome = if setup { client.set_up("code", password) } else { client.connect(password) };
        assert!(matches!(outcome, ManagerLaneOutcome::Connected));
        bodies.push(requests.lock().unwrap().iter().map(|r| r.2.clone()).collect::<Vec<_>>());
    }
    assert_eq!(*inputs.lock().unwrap(), vec!["éabcdefghijk"; 4]);
    assert_eq!(bodies[0][0], bodies[1][0]);
    assert_eq!(bodies[0][2], bodies[1][2]);
    assert_eq!(bodies[2][1], bodies[3][1]);
}
