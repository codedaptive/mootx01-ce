// codechi:test zit
use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use super::apply_lane_control::apply_lane_control;
use super::manager_lane_client::ManagerLaneClient;
use super::manager_lane_http_request::ManagerLaneHttpRequest;
use super::manager_lane_http_response::ManagerLaneHttpResponse;
use super::manager_lane_transport::ManagerLaneTransport;
use super::manager_lane_transport_error::ManagerLaneTransportError;

struct FakeLane {
    paths: Arc<Mutex<Vec<String>>>,
    replies: Mutex<VecDeque<ManagerLaneHttpResponse>>,
}
impl ManagerLaneTransport for FakeLane {
    fn send(&self, request: &ManagerLaneHttpRequest) -> Result<ManagerLaneHttpResponse, ManagerLaneTransportError> {
        self.paths.lock().unwrap().push(request.path.clone());
        Ok(self.replies.lock().unwrap().pop_front().unwrap())
    }
}
fn response(status: u16, body: &[u8], retry: Option<&str>) -> ManagerLaneHttpResponse {
    ManagerLaneHttpResponse {
        status, body: body.to_vec(),
        headers: retry.map(|value| vec![("Retry-After".into(), value.into())]).unwrap_or_default(),
    }
}
fn client(paths: Arc<Mutex<Vec<String>>>, replies: Vec<ManagerLaneHttpResponse>) -> ManagerLaneClient {
    ManagerLaneClient::new(
        Box::new(|| Some(12345)),
        Box::new(FakeLane { paths, replies: Mutex::new(replies.into()) }),
        Box::new(|_, _, _| Some([42; 32])),
        Box::new(|n| vec![7; n]),
    )
}

#[test]
fn route_maps_states_and_never_echoes_password() {
    let paths = Arc::new(Mutex::new(Vec::new()));
    let client = client(paths.clone(), vec![
        response(200, br#"{"exchange":"exchange-1","serverFirst":"r=BwcHBwcHBwcHBwcHBwcHBwcHserver,s=BwcHBwcHBwcHBwcHBwcHBw==,i=600000"}"#, None),
        response(200, br#"{"serverFinal":"v=tM7tjmAxDTZJ8ioX/i3WC6WXYCxAXg+F75ro9FsKH1E=","token":"session-1"}"#, None),
        response(200, br#"{"jsonrpc":"2.0","id":1,"result":{}}"#, None),
        response(429, br#"{"error":"throttled"}"#, Some("30")),
        response(503, br#"{"error":"busy"}"#, Some("1")),
    ]);
    let status = apply_lane_control("/api/control/lane/status", b"ignored", &client, None);
    assert!(status.ok);
    assert_eq!(status.json, br#"{"ok":true,"state":"needs_password"}"#);
    let connected = apply_lane_control("/api/control/lane/connect", br#"{"password":"secret-password"}"#, &client, None);
    assert!(connected.ok);
    assert_eq!(connected.json, br#"{"ok":true,"state":"connected"}"#);
    let throttled = apply_lane_control("/api/control/lane/connect", br#"{"password":"secret-password"}"#, &client, None);
    assert!(!throttled.ok);
    assert_eq!(throttled.json, br#"{"error":"throttled","ok":false,"retryAfterSeconds":30,"state":"refused"}"#);
    let busy = apply_lane_control("/api/control/lane/status", b"ignored", &client, None);
    assert!(!busy.ok);
    assert_eq!(busy.json, br#"{"error":"busy","ok":false,"retryAfterSeconds":1,"state":"refused"}"#);
    let malformed = apply_lane_control("/api/control/lane/setup", br#"{"code":"setup-code"}"#, &client, None);
    assert!(!malformed.ok);
    assert_eq!(malformed.json, br#"{"error":"invalid_request","ok":false,"state":"refused"}"#);
    assert_eq!(*paths.lock().unwrap(), ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/manager/auth/start", "/mcp"]);
}

#[test]
fn invalid_request() {
    let paths = Arc::new(Mutex::new(Vec::new()));
    let client = client(paths.clone(), vec![]);
    for (path, body) in [
        ("/api/control/lane/setup", br#"{"code":"setup-code"}"#.as_slice()),
        ("/api/control/lane/setup", b"not json".as_slice()),
        ("/api/control/lane/connect", br#"{"password":42}"#.as_slice()),
        ("/api/control/lane/connect", br#"{}"#.as_slice()),
    ] {
        let result = apply_lane_control(path, body, &client, None);
        assert!(!result.ok);
        assert_eq!(result.json, br#"{"error":"invalid_request","ok":false,"state":"refused"}"#);
    }
    assert!(paths.lock().unwrap().is_empty());
}

#[test]
fn unknown_path() {
    let paths = Arc::new(Mutex::new(Vec::new()));
    let client = client(paths.clone(), vec![]);
    let result = apply_lane_control("/api/control/lane/unknown", br#"{"password":"secret-password"}"#, &client, None);
    assert!(!result.ok);
    assert_eq!(result.json, br#"{"detail":"unknown control verb","ok":false}"#);
    assert!(paths.lock().unwrap().is_empty());
}
