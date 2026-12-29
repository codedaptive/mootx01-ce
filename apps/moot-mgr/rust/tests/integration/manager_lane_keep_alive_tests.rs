// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).
use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicU8, AtomicUsize, Ordering};
use std::time::UNIX_EPOCH;
use moot_mgr::manager_lane::{apply_lane_control, KeepAliveCancel, KeepAliveSleeper, ManagerLaneCheck, ManagerLaneClient, ManagerLaneError, ManagerLaneHttpRequest, ManagerLaneHttpResponse, ManagerLaneKeepAlive, ManagerLaneKeepAliveStep, ManagerLaneOutcome, ManagerLaneTransport, ManagerLaneTransportError};
use moot_mgr::{EstateAdmin, HttpReadApi, ManagerConfig, MootManager};

#[derive(Default)]
pub(super) struct Lane { pub(super) mode: AtomicU8, pub(super) count: AtomicUsize, pub(super) expire: AtomicBool, pub(super) paths: Mutex<Vec<String>>, pub(super) auth: Mutex<Vec<Option<String>>>, pub(super) token_number: AtomicUsize }
struct Transport(Arc<Lane>);
impl ManagerLaneTransport for Transport {
    fn send(&self, request: &ManagerLaneHttpRequest) -> Result<ManagerLaneHttpResponse, ManagerLaneTransportError> {
        self.0.count.fetch_add(1, Ordering::SeqCst);
        self.0.paths.lock().unwrap().push(request.path.clone());
        self.0.auth.lock().unwrap().push(request.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("authorization")).map(|(_, v)| v.clone()));
        if request.path == "/mcp" && self.0.expire.swap(false, Ordering::SeqCst) {
            return Ok(ManagerLaneHttpResponse { status: 401, headers: vec![], body: br#"{"error":"token_invalid"}"#.to_vec() });
        }
        let mode = self.0.mode.load(Ordering::SeqCst);
        if request.path == "/mcp" && mode == 7 {
            return Ok(ManagerLaneHttpResponse { status: 200, headers: vec![], body: br#"{"jsonrpc":"2.0","id":1}"#.to_vec() });
        }
        if request.path == "/manager/auth/start" && mode == 5 {
            return Ok(ManagerLaneHttpResponse { status: 429, headers: vec![("Retry-After".into(), "30".into())], body: br#"{"error":"throttled"}"#.to_vec() });
        }
        if request.path == "/manager/auth/start" && mode == 6 {
            return Ok(ManagerLaneHttpResponse { status: 503, headers: vec![], body: br#"{"error":"busy"}"#.to_vec() });
        }
        if request.path == "/manager/auth/finish" && mode == 3 {
            return Ok(ManagerLaneHttpResponse { status: 429, headers: vec![("Retry-After".into(), "1".into())], body: br#"{"error":"throttled"}"#.to_vec() });
        }
        if request.path == "/manager/auth/finish" && mode == 4 {
            return Ok(ManagerLaneHttpResponse { status: 200, headers: vec![], body: br#"{"unexpected":"body"}"#.to_vec() });
        }
        if request.path == "/manager/auth/finish" && mode == 0 {
            let n = self.0.token_number.fetch_add(1, Ordering::SeqCst) + 1;
            return Ok(ManagerLaneHttpResponse { status: 200, headers: vec![], body: format!(r#"{{"serverFinal":"v=tM7tjmAxDTZJ8ioX/i3WC6WXYCxAXg+F75ro9FsKH1E=","token":"session-{n}"}}"#).into_bytes() });
        }
        let (status, body) = match (request.path.as_str(), mode) {
            ("/manager/auth/start", _) => (200, br#"{"exchange":"exchange","serverFirst":"r=BwcHBwcHBwcHBwcHBwcHBwcHserver,s=BwcHBwcHBwcHBwcHBwcHBw==,i=600000"}"#.as_slice()),
            ("/manager/auth/finish", 1) => (401, br#"{"error":"unauthorized"}"#.as_slice()),
            ("/manager/auth/finish", 2) => (200, br#"{"serverFinal":"v=AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=","token":"session"}"#.as_slice()),
            ("/manager/auth/finish", _) => (200, br#"{"serverFinal":"v=tM7tjmAxDTZJ8ioX/i3WC6WXYCxAXg+F75ro9FsKH1E=","token":"session"}"#.as_slice()),
            ("/mcp", _) => (200, br#"{"jsonrpc":"2.0","id":1,"result":{}}"#.as_slice()),
            _ => panic!("unexpected lane request"),
        };
        Ok(ManagerLaneHttpResponse { status, headers: vec![], body: body.to_vec() })
    }
}
pub(super) fn client(lane: Arc<Lane>) -> ManagerLaneClient {
    ManagerLaneClient::new(Box::new(|| Some(12345)), Box::new(Transport(lane)), Box::new(|_, _, _| Some([42; 32])), Box::new(|n| vec![7; n]))
}
struct StopSleeper;
impl KeepAliveSleeper for StopSleeper {
    fn sleep(&self, _: u64, _: &KeepAliveCancel) -> bool { false }
}
fn keep_alive(client: Arc<ManagerLaneClient>) -> Arc<ManagerLaneKeepAlive> {
    ManagerLaneKeepAlive::new(Box::new(move || client.check()), Box::new(StopSleeper), Box::new(|| UNIX_EPOCH), Box::new(|_| {}))
}
pub(super) fn api(lane: Arc<Lane>) -> HttpReadApi {
    let dir = std::env::temp_dir().join(format!("mgr-keepalive-{}", uuid::Uuid::new_v4()));
    let manager = Arc::new(Mutex::new(MootManager::new(ManagerConfig::new(dir.join("stats.sqlite").to_string_lossy().into_owned(), 100_000, 3600))));
    let admin = Arc::new(Mutex::new(EstateAdmin::new(dir.join("estates").to_string_lossy().into_owned(), dir.join("identity").to_string_lossy().into_owned())));
    HttpReadApi::new(manager, admin, 0, "test-token-0123456789".into(), 0.0).with_lane_client(client(lane))
}
pub(super) fn request(port: u16, origin: &str) -> String {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream.write_all(format!("GET /api/lane HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n{origin}Connection: close\r\n\r\n").as_bytes()).unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}

#[test]
fn no_credential_never_sends() {
    let lane = Arc::new(Lane::default());
    let keep_alive = keep_alive(Arc::new(client(lane.clone())));
    for _ in 0..3 {
        assert_eq!(keep_alive.tick(), ManagerLaneKeepAliveStep::Wait { seconds: 5 });
        assert_eq!(keep_alive.latest().outcome, Some(ManagerLaneOutcome::NeedsPassword));
    }
    assert_eq!(lane.count.load(Ordering::SeqCst), 0);
}
#[test]
fn wrong_password_drops_credential_before_next_tick() {
    let lane = Arc::new(Lane::default());
    let client = Arc::new(client(lane.clone()));
    let keep_alive = keep_alive(client.clone());
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    lane.expire.store(true, Ordering::SeqCst);
    lane.mode.store(1, Ordering::SeqCst);
    assert_eq!(keep_alive.tick(), ManagerLaneKeepAliveStep::Stop);
    assert_eq!(keep_alive.latest().outcome, Some(ManagerLaneOutcome::Failed(ManagerLaneError::PasswordWrong)));
    assert_eq!(lane.count.load(Ordering::SeqCst), 6);
    assert_eq!(keep_alive.tick(), ManagerLaneKeepAliveStep::Wait { seconds: 5 });
    assert_eq!(keep_alive.latest().outcome, Some(ManagerLaneOutcome::NeedsPassword));
    assert_eq!(lane.count.load(Ordering::SeqCst), 6);
}
#[test]
fn user_status_after_unverified_rearms() {
    let lane = Arc::new(Lane::default());
    let client = Arc::new(client(lane.clone()));
    let keep_alive = keep_alive(client.clone());
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    lane.expire.store(true, Ordering::SeqCst);
    lane.mode.store(2, Ordering::SeqCst);
    assert_eq!(keep_alive.tick(), ManagerLaneKeepAliveStep::Stop);
    assert!(!keep_alive.latest().automatic);
    lane.mode.store(0, Ordering::SeqCst);
    assert!(apply_lane_control("/api/control/lane/status", b"", &client, Some(&keep_alive)).ok);
    assert_eq!(keep_alive.latest().outcome, Some(ManagerLaneOutcome::Connected));
    assert!(keep_alive.latest().automatic);
}
#[test]
fn malformed_control_does_not_record() {
    let lane = Arc::new(Lane::default());
    let client = Arc::new(client(lane.clone()));
    let keep_alive = keep_alive(client.clone());
    keep_alive.record_user_check(ManagerLaneCheck::from_last_step(ManagerLaneOutcome::Failed(ManagerLaneError::DaemonNotVerified), None));
    let before = keep_alive.latest();
    assert!(!apply_lane_control("/api/control/lane/connect", b"{}", &client, Some(&keep_alive)).ok);
    assert_eq!(keep_alive.latest(), before);
    assert_eq!(lane.count.load(Ordering::SeqCst), 0);
}
#[test]
fn lane_route_serves_cached_status_and_rejects_foreign_origin() {
    let lane = Arc::new(Lane::default());
    let api = Arc::new(api(lane.clone()));
    api.clone().start().unwrap();
    let response = request(api.bound_port(), "");
    assert!(response.starts_with("HTTP/1.1 200 OK\r\n"));
    let body: serde_json::Value = serde_json::from_str(response.split_once("\r\n\r\n").unwrap().1).unwrap();
    assert_eq!(body["state"], "not_checked");
    assert_eq!(lane.count.load(Ordering::SeqCst), 0);
    let refused = request(api.bound_port(), "Origin: http://evil.example\r\n");
    assert!(refused.starts_with("HTTP/1.1 403 Forbidden\r\n"));
    assert_eq!(lane.count.load(Ordering::SeqCst), 0);
    api.stop();
}
#[test]
fn keep_alive_stops_with_listener() {
    let api = api(Arc::new(Lane::default()));
    api.start_lane_keep_alive();
    let keep_alive = api.lane_keep_alive();
    assert_eq!(keep_alive.loop_launches(), 1);
    api.stop();
    let launches = keep_alive.loop_launches();
    keep_alive.record_user_check(ManagerLaneCheck::from_last_step(ManagerLaneOutcome::Connected, None));
    assert_eq!(keep_alive.loop_launches(), launches);
    assert_eq!(keep_alive.latest().outcome, Some(ManagerLaneOutcome::Connected));
}

#[test]
fn read_response_does_not_call_lane() {
    let lane = Arc::new(Lane::default());
    let api = api(lane.clone());
    for _ in 0..2 {
        let (status, _, body) = api.lane_connection_response();
        assert_eq!(status, 200);
        assert_eq!(serde_json::from_slice::<serde_json::Value>(&body).unwrap()["state"], "not_checked");
    }
    assert_eq!(lane.count.load(Ordering::SeqCst), 0);
}
