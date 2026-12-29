use std::collections::VecDeque;
use std::sync::{mpsc, Arc, Mutex};
use std::sync::atomic::Ordering;
use std::time::UNIX_EPOCH;
use moot_mgr::manager_lane::{apply_lane_control, KeepAliveCancel, KeepAliveSleeper, ManagerLaneClient, ManagerLaneError, ManagerLaneKeepAlive, ManagerLaneOutcome};
use super::manager_lane_keep_alive_tests::{client, Lane};

type Jobs = Arc<Mutex<VecDeque<Box<dyn FnOnce() + Send>>>>;
struct Park { started: mpsc::Sender<()>, release: Mutex<mpsc::Receiver<()>> }
impl KeepAliveSleeper for Park {
    fn sleep(&self, _: u64, cancel: &KeepAliveCancel) -> bool {
        self.started.send(()).unwrap();
        self.release.lock().unwrap().recv().unwrap();
        assert!(cancel.is_cancelled());
        false
    }
}
fn keep_alive(client: Arc<ManagerLaneClient>) -> (Arc<ManagerLaneKeepAlive>, Jobs, mpsc::Receiver<()>, mpsc::Sender<()>) {
    let (started, events) = mpsc::channel();
    let (release, gate) = mpsc::channel();
    let jobs: Jobs = Arc::new(Mutex::new(VecDeque::new()));
    let saved = jobs.clone();
    let loop_ = ManagerLaneKeepAlive::new(Box::new(move || client.check()), Box::new(Park { started, release: Mutex::new(gate) }), Box::new(|| UNIX_EPOCH), Box::new(move |job| saved.lock().unwrap().push_back(job)));
    (loop_, jobs, events, release)
}
fn exercise_user_finish(path: &str, mode: u8, expected: ManagerLaneError, rearm: bool) {
    let lane = Arc::new(Lane::default());
    let client = Arc::new(client(lane.clone()));
    assert_eq!(client.connect("password"), ManagerLaneOutcome::Connected);
    let (loop_, jobs, events, release) = keep_alive(client.clone());
    loop_.start();
    let task = std::thread::spawn(jobs.lock().unwrap().pop_front().unwrap());
    events.recv().unwrap();
    assert_eq!(loop_.latest().outcome, Some(ManagerLaneOutcome::Connected));
    assert_eq!(loop_.loop_launches(), 1);
    lane.expire.store(true, Ordering::SeqCst);
    lane.mode.store(mode, Ordering::SeqCst);
    let before = lane.paths.lock().unwrap().len();
    let body = if path.ends_with("connect") { br#"{"password":"password"}"#.as_slice() } else { b"".as_slice() };
    assert!(!apply_lane_control(path, body, &client, Some(&loop_)).ok);
    let after_user = lane.paths.lock().unwrap().clone();
    assert_eq!(after_user[before..].iter().filter(|p| p.as_str() == "/manager/auth/finish").count(), 1);
    assert_eq!(loop_.latest().outcome, Some(ManagerLaneOutcome::Failed(expected)));
    assert!(!loop_.latest().automatic);
    assert_eq!(loop_.loop_launches(), 1);
    assert!(jobs.lock().unwrap().is_empty());
    release.send(()).unwrap();
    task.join().unwrap();
    assert_eq!(*lane.paths.lock().unwrap(), after_user);
    if rearm {
        lane.mode.store(0, Ordering::SeqCst);
        assert!(apply_lane_control("/api/control/lane/status", b"", &client, Some(&loop_)).ok);
        assert_eq!(loop_.latest().outcome, Some(ManagerLaneOutcome::Connected));
        assert!(loop_.latest().automatic);
        assert_eq!(loop_.loop_launches(), 2);
        assert_eq!(jobs.lock().unwrap().len(), 1);
    }
    loop_.stop();
}
#[test]
fn unverified_user_finish_stops_without_relaunch() {
    for (path, mode, expected) in [
        ("/api/control/lane/connect", 3, ManagerLaneError::Throttled { retry_after_seconds: Some(1) }),
        ("/api/control/lane/connect", 4, ManagerLaneError::BadResponse),
        ("/api/control/lane/status", 3, ManagerLaneError::Throttled { retry_after_seconds: Some(1) }),
        ("/api/control/lane/status", 4, ManagerLaneError::BadResponse),
    ] { exercise_user_finish(path, mode, expected, false); }
}
#[test]
fn later_user_status_rearms_after_unverified_user_finish() {
    exercise_user_finish("/api/control/lane/status", 3, ManagerLaneError::Throttled { retry_after_seconds: Some(1) }, true);
}
