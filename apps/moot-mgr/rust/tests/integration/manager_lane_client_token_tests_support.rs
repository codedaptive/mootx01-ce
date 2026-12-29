use std::sync::{mpsc, Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicU16, AtomicU8, AtomicUsize, Ordering};
use moot_mgr::manager_lane::{ManagerLaneClient, ManagerLaneHttpRequest, ManagerLaneHttpResponse, ManagerLaneTransport, ManagerLaneTransportError};

pub(super) type Port = Arc<Mutex<Option<u16>>>;
#[derive(Clone, Debug)]
pub(super) struct Request { pub(super) port: u16, pub(super) path: String, pub(super) authorization: Option<String> }
pub(super) struct TokenLane {
    pub(super) requests: Mutex<Vec<Request>>,
    pub(super) mode: AtomicU8,
    pub(super) expire: AtomicBool,
    pub(super) block_port: AtomicU16,
    pub(super) salt: AtomicU8,
    pub(super) hold: AtomicU8,
    pub(super) repeat_token: AtomicBool,
    pub(super) started: mpsc::Sender<()>,
    pub(super) release: Mutex<mpsc::Receiver<()>>,
    tokens: AtomicUsize,
}
impl TokenLane {
    pub(super) fn new() -> (Arc<Self>, mpsc::Receiver<()>, mpsc::Sender<()>) {
        let (started, events) = mpsc::channel();
        let (release, gate) = mpsc::channel();
        (Arc::new(Self { requests: Mutex::new(vec![]), mode: AtomicU8::new(0), expire: AtomicBool::new(false), block_port: AtomicU16::new(0), salt: AtomicU8::new(7), hold: AtomicU8::new(0), repeat_token: AtomicBool::new(false), started, release: Mutex::new(gate), tokens: AtomicUsize::new(0) }), events, release)
    }
    pub(super) fn recorded(&self) -> Vec<Request> { self.requests.lock().unwrap().clone() }
}
struct Transport(Arc<TokenLane>);
fn response(status: u16, body: serde_json::Value, retry: Option<&str>) -> Result<ManagerLaneHttpResponse, ManagerLaneTransportError> {
    Ok(ManagerLaneHttpResponse { status, headers: retry.map(|x| vec![("Retry-After".into(), x.into())]).unwrap_or_default(), body: serde_json::to_vec(&body).unwrap() })
}
impl ManagerLaneTransport for Transport {
    fn send(&self, req: &ManagerLaneHttpRequest) -> Result<ManagerLaneHttpResponse, ManagerLaneTransportError> {
        self.0.requests.lock().unwrap().push(Request { port: req.port, path: req.path.clone(), authorization: req.headers.iter().find(|(k, _)| k.eq_ignore_ascii_case("authorization")).map(|(_, v)| v.clone()) });
        if req.port == self.0.block_port.load(Ordering::SeqCst) { return Err(ManagerLaneTransportError::Io); }
        let hold = self.0.hold.load(Ordering::SeqCst);
        let request_salt = self.0.salt.load(Ordering::SeqCst);
        let parked = (matches!(hold, 1 | 2) && req.path == "/mcp") || (hold == 3 && req.path == "/manager/auth/finish") || (hold == 4 && req.path == "/manager/auth/start");
        if parked {
            let held_mode = self.0.mode.load(Ordering::SeqCst);
            self.0.hold.store(0, Ordering::SeqCst);
            self.0.started.send(()).unwrap();
            self.0.release.lock().unwrap().recv().unwrap();
            if hold == 1 { return response(401, serde_json::json!({"error":"token_invalid"}), None); }
            if hold == 2 && held_mode == 7 { return response(503, serde_json::json!({"error":"unavailable"}), None); }
            if hold == 2 { return response(200, serde_json::json!({"result":{}}), None); }
        }
        let mode = self.0.mode.load(Ordering::SeqCst);
        match req.path.as_str() {
            "/manager/setup" if mode == 17 => response(403, serde_json::json!({"error":"setup_refused"}), None),
            "/manager/setup" => Ok(ManagerLaneHttpResponse { status: 204, headers: vec![], body: vec![] }),
            "/manager/auth/start" if mode == 5 => response(429, serde_json::json!({"error":"throttled"}), Some("30")),
            "/manager/auth/start" if mode == 6 => response(503, serde_json::json!({"error":"busy"}), None),
            "/manager/auth/start" => {
                let salt = if hold == 4 || self.0.salt.load(Ordering::SeqCst) == 8 { "CAgICAgICAgICAgICAgICA==" } else { "BwcHBwcHBwcHBwcHBwcHBw==" };
                response(200, serde_json::json!({"exchange":"exchange","serverFirst":format!("r=BwcHBwcHBwcHBwcHBwcHBwcHserver,s={salt},i=600000")}), None)
            }
            "/manager/auth/finish" if mode == 2 => response(429, serde_json::json!({"error":"throttled"}), Some("1")),
            "/manager/auth/finish" if mode == 3 => response(200, serde_json::json!({"unexpected":"body"}), None),
            "/manager/auth/finish" if mode == 4 => response(401, serde_json::json!({"error":"unauthorized"}), None),
            "/manager/auth/finish" => {
                let number = self.0.tokens.fetch_add(1, Ordering::SeqCst) + 1;
                let signature = if mode == 1 { "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=" } else if request_salt == 8 { "ffOZDtm2mnnDFE5pa1ooqDjZK7oXQdWvKEWte6oTIRw=" } else { "tM7tjmAxDTZJ8ioX/i3WC6WXYCxAXg+F75ro9FsKH1E=" };
                let token = if self.0.repeat_token.load(Ordering::SeqCst) { "token-1".to_owned() } else { format!("token-{number}") };
                response(200, serde_json::json!({"serverFinal":format!("v={signature}"),"token":token}), None)
            }
            "/mcp" if self.0.expire.swap(false, Ordering::SeqCst) || mode == 8 => response(401, serde_json::json!({"error":"token_invalid"}), None),
            "/mcp" if mode == 7 => response(503, serde_json::json!({"error":"unavailable"}), None),
            "/mcp" if mode == 9 => response(200, serde_json::json!({"unexpected":true}), None),
            "/mcp" if mode == 10 => Err(ManagerLaneTransportError::Io),
            "/mcp" if mode == 11 => response(401, serde_json::json!({"error":"token_required"}), None),
            "/mcp" if mode == 12 => Ok(ManagerLaneHttpResponse { status: 200, headers: vec![], body: b"not json".to_vec() }),
            "/mcp" if mode == 13 => response(500, serde_json::json!({"error":"failure"}), None),
            "/mcp" if mode == 14 => response(503, serde_json::json!({"error":"busy"}), Some("1")),
            "/mcp" if mode == 15 => response(429, serde_json::json!({"error":"throttled"}), Some("30")),
            "/mcp" if mode == 16 => Err(ManagerLaneTransportError::TooLarge),
            "/mcp" => response(200, serde_json::json!({"jsonrpc":"2.0","id":1,"result":{}}), None),
            _ => panic!("unexpected path"),
        }
    }
}
pub(super) fn client(lane: Arc<TokenLane>, port: Port) -> Arc<ManagerLaneClient> {
    Arc::new(ManagerLaneClient::new(Box::new(move || *port.lock().unwrap()), Box::new(Transport(lane)), Box::new(|_, _, _| Some([42; 32])), Box::new(|n| vec![7; n])))
}
pub(super) fn port() -> Port { Arc::new(Mutex::new(Some(12345))) }
pub(super) fn paths(records: &[Request]) -> Vec<&str> { records.iter().map(|r| r.path.as_str()).collect() }
