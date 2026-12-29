use std::collections::VecDeque;
use std::sync::{mpsc, Arc, Mutex};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::time::UNIX_EPOCH;
use moot_mgr::manager_lane::{apply_lane_control, KeepAliveCancel, KeepAliveSleeper, ManagerLaneClient, ManagerLaneHttpRequest, ManagerLaneHttpResponse, ManagerLaneKeepAlive, ManagerLaneKeepAliveStep, ManagerLaneOutcome, ManagerLaneTransport, ManagerLaneTransportError};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scenario { Replacement, UserRefusal, QueuedAutomatic }
struct Lane {
    scenario: Scenario,
    armed: AtomicBool,
    expire: AtomicBool,
    parked: AtomicBool,
    requests: Mutex<Vec<(String, String)>>,
    event: mpsc::Sender<&'static str>,
    release: Mutex<mpsc::Receiver<()>>,
}
struct Transport(Arc<Lane>);
fn response(status: u16, body: &[u8], retry: bool) -> ManagerLaneHttpResponse {
    ManagerLaneHttpResponse { status, headers: if retry { vec![("Retry-After".into(), "1".into())] } else { vec![] }, body: body.to_vec() }
}
impl ManagerLaneTransport for Transport {
    fn send(&self, request: &ManagerLaneHttpRequest) -> Result<ManagerLaneHttpResponse, ManagerLaneTransportError> {
        let role = std::thread::current().name().unwrap_or("loop").to_string();
        self.0.requests.lock().unwrap().push((role.clone(), request.path.clone()));
        let armed = self.0.armed.load(Ordering::SeqCst);
        if armed && role == "automatic" && request.path == "/mcp" { self.0.event.send("automatic ping").unwrap(); }
        if armed && request.path == "/manager/auth/start" {
            let park_role = if self.0.scenario == Scenario::QueuedAutomatic { "user" } else { "automatic" };
            if role == park_role && !self.0.parked.swap(true, Ordering::SeqCst) {
                self.0.event.send("start parked").unwrap();
                self.0.release.lock().unwrap().recv().unwrap();
            }
            if self.0.scenario == Scenario::Replacement && role == "user" {
                return Ok(response(503, br#"{"error":"busy"}"#, true));
            }
        }
        if armed && request.path == "/manager/auth/finish" {
            let refuse = match self.0.scenario { Scenario::Replacement => role == "automatic", _ => role == "user" };
            if refuse { return Ok(response(429, br#"{"error":"throttled"}"#, true)); }
        }
        if armed && request.path == "/mcp" && role == "automatic" && self.0.expire.swap(false, Ordering::SeqCst) {
            return Ok(response(401, br#"{"error":"token_invalid"}"#, false));
        }
        let body = match request.path.as_str() {
            "/manager/auth/start" => br#"{"exchange":"exchange","serverFirst":"r=BwcHBwcHBwcHBwcHBwcHBwcHserver,s=BwcHBwcHBwcHBwcHBwcHBw==,i=600000"}"#.as_slice(),
            "/manager/auth/finish" => br#"{"serverFinal":"v=tM7tjmAxDTZJ8ioX/i3WC6WXYCxAXg+F75ro9FsKH1E=","token":"session"}"#.as_slice(),
            "/mcp" => br#"{"jsonrpc":"2.0","id":1,"result":{}}"#.as_slice(),
            _ => panic!("unexpected lane request"),
        };
        Ok(response(200, body, false))
    }
}
type Jobs = Arc<Mutex<VecDeque<Box<dyn FnOnce() + Send>>>>;
struct Sleeper(AtomicUsize);
impl KeepAliveSleeper for Sleeper {
    fn sleep(&self, _: u64, _: &KeepAliveCancel) -> bool { self.0.fetch_add(1, Ordering::SeqCst) == 0 }
}
struct Harness {
    lane: Arc<Lane>, client: Arc<ManagerLaneClient>, keep_alive: Arc<ManagerLaneKeepAlive>, jobs: Jobs,
    events: mpsc::Receiver<&'static str>, release: mpsc::Sender<()>,
}
impl Harness {
    fn new(scenario: Scenario) -> Self {
        let (event, events) = mpsc::channel();
        let (release, gate) = mpsc::channel();
        let lane = Arc::new(Lane { scenario, armed: AtomicBool::new(false), expire: AtomicBool::new(true), parked: AtomicBool::new(false), requests: Mutex::new(vec![]), event, release: Mutex::new(gate) });
        let client = Arc::new(ManagerLaneClient::new(Box::new(|| Some(12345)), Box::new(Transport(lane.clone())), Box::new(|_, _, _| Some([42; 32])), Box::new(|n| vec![7; n])));
        assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
        let jobs: Jobs = Arc::new(Mutex::new(VecDeque::new()));
        let saved = jobs.clone(); let checked = client.clone();
        let keep_alive = ManagerLaneKeepAlive::new(Box::new(move || checked.check()), Box::new(Sleeper(AtomicUsize::new(0))), Box::new(|| UNIX_EPOCH), Box::new(move |job| saved.lock().unwrap().push_back(job)));
        lane.armed.store(true, Ordering::SeqCst);
        Self { lane, client, keep_alive, jobs, events, release }
    }
    fn wait_event(&self, wanted: &'static str) {
        loop { if self.events.recv().unwrap() == wanted { return; } }
    }
}
fn auto(loop_: Arc<ManagerLaneKeepAlive>) -> std::thread::JoinHandle<ManagerLaneKeepAliveStep> {
    std::thread::Builder::new().name("automatic".into()).spawn(move || loop_.tick()).unwrap()
}
fn user(client: Arc<ManagerLaneClient>, loop_: Arc<ManagerLaneKeepAlive>, path: &'static str) -> std::thread::JoinHandle<()> {
    std::thread::Builder::new().name("user".into()).spawn(move || {
        let body = if path.ends_with("connect") { br#"{"password":"password"}"#.as_slice() } else { b"".as_slice() };
        let _ = apply_lane_control(path, body, &client, Some(&loop_));
    }).unwrap()
}

#[test]
fn inflight_stop_survives_user_rearm() {
    let h = Harness::new(Scenario::Replacement);
    h.keep_alive.start();
    drop(h.jobs.lock().unwrap().pop_front().unwrap());
    let automatic = auto(h.keep_alive.clone());
    h.wait_event("start parked");
    let begun = h.client.user_verbs_begun();
    let user = user(h.client.clone(), h.keep_alive.clone(), "/api/control/lane/status");
    while h.client.user_verbs_begun() == begun { std::thread::yield_now(); }
    h.release.send(()).unwrap();
    assert_eq!(automatic.join().unwrap(), ManagerLaneKeepAliveStep::Stop);
    user.join().unwrap();
    let before = h.lane.requests.lock().unwrap().len();
    let job = h.jobs.lock().unwrap().pop_front().unwrap(); job();
    let requests = h.lane.requests.lock().unwrap();
    assert!(requests[before..].is_empty(), "automatic requests after first wait: {:?}", &requests[before..]);
    drop(requests);
    h.keep_alive.stop();
}

#[test]
fn no_automatic_finish_after_refused_user_finish() {
    let h = Harness::new(Scenario::UserRefusal);
    let automatic = auto(h.keep_alive.clone());
    h.wait_event("start parked");
    let begun = h.client.user_verbs_begun();
    let user = user(h.client.clone(), h.keep_alive.clone(), "/api/control/lane/connect");
    while h.client.user_verbs_begun() == begun { std::thread::yield_now(); }
    h.release.send(()).unwrap();
    automatic.join().unwrap();
    user.join().unwrap();
    let requests = h.lane.requests.lock().unwrap();
    let refused = requests.iter().position(|(role, path)| role == "user" && path == "/manager/auth/finish").unwrap();
    assert!(requests[refused + 1..].iter().all(|(role, path)| role != "automatic" || path != "/manager/auth/finish"), "wire after user refusal: {:?}", &requests[refused + 1..]);
}

#[test]
fn automatic_tick_after_refused_user_finish_sends_nothing() {
    let h = Harness::new(Scenario::QueuedAutomatic);
    let begun = h.client.user_verbs_begun();
    let user = user(h.client.clone(), h.keep_alive.clone(), "/api/control/lane/connect");
    while h.client.user_verbs_begun() == begun { std::thread::yield_now(); }
    h.wait_event("start parked");
    let (entered, entering) = mpsc::channel();
    let keep_alive = h.keep_alive.clone();
    let automatic = std::thread::Builder::new().name("automatic".into()).spawn(move || {
        entered.send(()).unwrap();
        keep_alive.tick()
    }).unwrap();
    entering.recv().unwrap();
    h.release.send(()).unwrap();
    user.join().unwrap();
    let step = automatic.join().unwrap();
    let requests = h.lane.requests.lock().unwrap();
    assert_eq!(requests[3..], [("user".into(), "/manager/auth/start".into()), ("user".into(), "/manager/auth/finish".into())]);
    assert_eq!(step, ManagerLaneKeepAliveStep::Stop);
}
