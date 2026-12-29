use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::sync::atomic::Ordering;
use std::time::UNIX_EPOCH;
use moot_mgr::manager_lane::{apply_lane_control, KeepAliveCancel, KeepAliveSleeper, ManagerLaneClient, ManagerLaneError, ManagerLaneKeepAlive, ManagerLaneKeepAliveStep, ManagerLaneOutcome};
use super::manager_lane_keep_alive_tests::{api, client, request, Lane};

type Jobs = Arc<Mutex<VecDeque<Box<dyn FnOnce() + Send>>>>;
struct Sleeper { waits: Arc<Mutex<Vec<u64>>>, stop_at: usize }
impl KeepAliveSleeper for Sleeper {
    fn sleep(&self, seconds: u64, _: &KeepAliveCancel) -> bool {
        let mut waits = self.waits.lock().unwrap(); waits.push(seconds); waits.len() < self.stop_at
    }
}
fn loop_for(client: Arc<ManagerLaneClient>, stop_at: usize) -> (Arc<ManagerLaneKeepAlive>, Arc<Mutex<Vec<u64>>>, Jobs) {
    let waits = Arc::new(Mutex::new(vec![]));
    let jobs: Jobs = Arc::new(Mutex::new(VecDeque::new()));
    let saved = jobs.clone();
    let loop_ = ManagerLaneKeepAlive::new(Box::new(move || client.check()), Box::new(Sleeper { waits: waits.clone(), stop_at }), Box::new(|| UNIX_EPOCH), Box::new(move |job| saved.lock().unwrap().push_back(job)));
    (loop_, waits, jobs)
}
#[test]
fn malformed_held_ping_reexchanges_then_stops_at_unverified_finish() {
    let lane = Arc::new(Lane::default());
    let client = Arc::new(client(lane.clone()));
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    lane.mode.store(7, Ordering::SeqCst);
    let (loop_, _, _) = loop_for(client, 1);
    assert_eq!(loop_.tick(), ManagerLaneKeepAliveStep::Wait { seconds: 5 });
    assert_eq!(loop_.latest().outcome, Some(ManagerLaneOutcome::Failed(ManagerLaneError::BadResponse)));
    assert!(loop_.latest().automatic);
    lane.mode.store(3, Ordering::SeqCst);
    assert_eq!(loop_.tick(), ManagerLaneKeepAliveStep::Stop);
    assert_eq!(loop_.latest().outcome, Some(ManagerLaneOutcome::Failed(ManagerLaneError::Throttled { retry_after_seconds: Some(1) })));
    assert!(!loop_.latest().automatic);
    assert_eq!(*lane.paths.lock().unwrap(), ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp", "/manager/auth/start", "/manager/auth/finish"]);
    let auth = lane.auth.lock().unwrap();
    assert_eq!(auth[3].as_deref(), Some("Bearer session-1"));
    assert!(auth[4..].iter().all(|value| value.as_deref() != Some("Bearer session-1")));
}

#[test]
fn unverified_finish_stops_after_one_proof() {
    for mode in [3, 4] {
        let lane = Arc::new(Lane::default()); let client = Arc::new(client(lane.clone()));
        assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
        lane.expire.store(true, Ordering::SeqCst); lane.mode.store(mode, Ordering::SeqCst);
        let (loop_, waits, _) = loop_for(client, 1);
        loop_.run(None);
        assert_eq!(*lane.paths.lock().unwrap(), ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp", "/manager/auth/start", "/manager/auth/finish"]);
        assert!(waits.lock().unwrap().is_empty());
        assert!(!loop_.latest().automatic);
    }
}
#[test]
fn start_refusals_wait_and_try_again() {
    for (mode, expected) in [(5, 30), (6, 5)] {
        let lane = Arc::new(Lane::default()); let client = Arc::new(client(lane.clone()));
        assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
        lane.expire.store(true, Ordering::SeqCst); lane.mode.store(mode, Ordering::SeqCst);
        let (loop_, waits, _) = loop_for(client, 2);
        loop_.run(None);
        assert_eq!(*lane.paths.lock().unwrap(), ["/manager/auth/start", "/manager/auth/finish", "/mcp", "/mcp", "/manager/auth/start", "/manager/auth/start"]);
        assert_eq!(*waits.lock().unwrap(), [expected, expected]);
        assert!(loop_.latest().automatic);
    }
}
#[test]
fn user_status_rearms_after_finish_stop() {
    let lane = Arc::new(Lane::default()); let client = Arc::new(client(lane.clone()));
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    lane.expire.store(true, Ordering::SeqCst); lane.mode.store(3, Ordering::SeqCst);
    let (loop_, _, jobs) = loop_for(client.clone(), 1);
    loop_.start();
    let job = jobs.lock().unwrap().pop_front().unwrap(); job();
    assert!(!loop_.latest().automatic);
    lane.mode.store(0, Ordering::SeqCst);
    assert!(apply_lane_control("/api/control/lane/status", b"", &client, Some(&loop_)).ok);
    assert_eq!(loop_.latest().outcome, Some(ManagerLaneOutcome::Connected));
    assert!(loop_.latest().automatic);
    assert_eq!(loop_.loop_launches(), 2);
    loop_.stop();
}
#[test]
fn lane_get_never_discloses_verified_token() {
    let lane = Arc::new(Lane::default());
    let api = Arc::new(api(lane.clone()));
    assert!(api.apply_control("/api/control/lane/connect", br#"{"password":"password"}"#).ok);
    assert_eq!(api.lane_keep_alive().tick(), ManagerLaneKeepAliveStep::Wait { seconds: 5 });
    api.clone().start().unwrap();
    let reply = request(api.bound_port(), "");
    assert!(reply.starts_with("HTTP/1.1 200 OK\r\n"));
    let body = reply.split_once("\r\n\r\n").unwrap().1;
    assert_eq!(serde_json::from_str::<serde_json::Value>(body).unwrap()["state"], "connected");
    assert!(!body.contains("session-1"));
    assert_eq!(lane.auth.lock().unwrap().last().unwrap().as_deref(), Some("Bearer session-1"));
    api.stop();
}
