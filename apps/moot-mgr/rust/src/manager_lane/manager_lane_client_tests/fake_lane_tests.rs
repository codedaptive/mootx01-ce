// codechi:test zit
use super::support::*;

#[test]
fn setup_rejects_short_grapheme_password_before_port_or_derivation() {
    let paths = Arc::new(Mutex::new(Vec::new()));
    let reads = Arc::new(AtomicUsize::new(0));
    let derives = Arc::new(AtomicUsize::new(0));
    let client = client(paths.clone(), reads.clone(), derives.clone(), 204, b"", false, Some(12345));
    assert!(matches!(client.set_up("setup-code", "1234567890👨‍👩"), ManagerLaneOutcome::Failed(ManagerLaneError::PasswordTooShort)));
    assert_eq!(reads.load(Ordering::SeqCst), 0);
    assert_eq!(derives.load(Ordering::SeqCst), 0);
    assert!(paths.lock().unwrap().is_empty());
}

#[test]
fn setup_rejects_short_password_before_port_or_derivation() {
    let paths = Arc::new(Mutex::new(Vec::new()));
    let reads = Arc::new(AtomicUsize::new(0));
    let derives = Arc::new(AtomicUsize::new(0));
    let client = client(paths.clone(), reads.clone(), derives.clone(), 204, b"", false, Some(12345));
    assert!(matches!(client.set_up("setup-code", "12345678901"), ManagerLaneOutcome::Failed(ManagerLaneError::PasswordTooShort)));
    assert_eq!(reads.load(Ordering::SeqCst), 0);
    assert_eq!(derives.load(Ordering::SeqCst), 0);
    assert!(paths.lock().unwrap().is_empty());
}

#[test]
fn fresh_status_does_not_read_port_or_send() {
    let paths = Arc::new(Mutex::new(Vec::new()));
    let reads = Arc::new(AtomicUsize::new(0));
    let client = client(paths.clone(), reads.clone(), Arc::new(AtomicUsize::new(0)), 200, b"", false, Some(12345));
    assert!(matches!(client.status(), ManagerLaneOutcome::NeedsPassword));
    assert_eq!(reads.load(Ordering::SeqCst), 0);
    assert!(paths.lock().unwrap().is_empty());
}

#[test]
fn missing_port_stops_before_transport() {
    let paths = Arc::new(Mutex::new(Vec::new()));
    let client = client(paths.clone(), Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)), 200, b"", false, None);
    assert!(matches!(client.connect("password"), ManagerLaneOutcome::Failed(ManagerLaneError::LaneNotRunning)));
    assert!(paths.lock().unwrap().is_empty());
}

#[test]
fn oversized_reply_is_bad_response() {
    let paths = Arc::new(Mutex::new(Vec::new()));
    let client = client(paths.clone(), Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)), 200, b"", true, Some(12345));
    assert!(matches!(client.connect("password"), ManagerLaneOutcome::Failed(ManagerLaneError::BadResponse)));
    assert_eq!(*paths.lock().unwrap(), ["/manager/auth/start"]);
}

#[test]
fn refused_setup_does_not_hold_credential_or_exchange() {
    let paths = Arc::new(Mutex::new(Vec::new()));
    let reads = Arc::new(AtomicUsize::new(0));
    let client = client(paths.clone(), reads.clone(), Arc::new(AtomicUsize::new(0)), 403, br#"{"error":"setup_refused"}"#, false, Some(12345));
    assert!(matches!(client.set_up("code", "secret-password"), ManagerLaneOutcome::Failed(ManagerLaneError::SetupRefused)));
    assert!(matches!(client.status(), ManagerLaneOutcome::NeedsPassword));
    assert_eq!(reads.load(Ordering::SeqCst), 1);
    assert_eq!(*paths.lock().unwrap(), ["/manager/setup"]);
}

#[test]
fn start_refusal_mapping() {
    for (status, body, expected) in [
        (403, br#"{"error":"setup_refused"}"#.as_slice(), ManagerLaneError::SetupRefused),
        (401, br#"{"error":"password_not_set"}"#.as_slice(), ManagerLaneError::PasswordNotSet),
        (503, br#"{"error":"unavailable"}"#.as_slice(), ManagerLaneError::Unavailable),
        (400, br#"{"error":"bad_request"}"#.as_slice(), ManagerLaneError::Refused { status: 400, code: Some("bad_request".into()) }),
    ] {
        let paths = Arc::new(Mutex::new(Vec::new()));
        let client = client(paths.clone(), Arc::new(AtomicUsize::new(0)), Arc::new(AtomicUsize::new(0)), status, body, false, Some(12345));
        match client.connect("password") { ManagerLaneOutcome::Failed(actual) => assert_eq!(actual, expected), _ => panic!("expected refusal") }
        assert_eq!(*paths.lock().unwrap(), ["/manager/auth/start"]);
    }
}
