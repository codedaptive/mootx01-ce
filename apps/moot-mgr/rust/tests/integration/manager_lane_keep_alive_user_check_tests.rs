use std::collections::VecDeque;
use std::sync::{mpsc, Arc, Mutex};
use std::time::UNIX_EPOCH;
use moot_mgr::manager_lane::{KeepAliveCancel, KeepAliveSleeper, ManagerLaneCheck, ManagerLaneError, ManagerLaneKeepAlive, ManagerLaneOutcome, ManagerLaneStep};

type Jobs = Arc<Mutex<VecDeque<Box<dyn FnOnce() + Send>>>>;

struct ParkingSleeper {
    events: mpsc::Sender<String>,
    releases: Mutex<mpsc::Receiver<()>>,
    count: Mutex<usize>,
}
impl KeepAliveSleeper for ParkingSleeper {
    fn sleep(&self, seconds: u64, cancel: &KeepAliveCancel) -> bool {
        let n = { let mut count = self.count.lock().unwrap(); *count += 1; *count };
        self.events.send(format!("sleep:{n}:{seconds}")).unwrap();
        self.releases.lock().unwrap().recv().unwrap();
        if cancel.is_cancelled() { self.events.send(format!("cancel:{n}")).unwrap(); return false; }
        true
    }
}
fn harness() -> (Arc<ManagerLaneKeepAlive>, Jobs, mpsc::Receiver<String>, mpsc::Sender<()>) {
    let (event_tx, events) = mpsc::channel();
    let (release, release_rx) = mpsc::channel();
    let checks = event_tx.clone();
    let jobs: Jobs = Arc::new(Mutex::new(VecDeque::new()));
    let saved = jobs.clone();
    let loop_ = ManagerLaneKeepAlive::new(
        Box::new(move || { checks.send("check".into()).unwrap(); ManagerLaneCheck { outcome: ManagerLaneOutcome::Connected, failed_step: None, server_verified: true } }),
        Box::new(ParkingSleeper { events: event_tx, releases: Mutex::new(release_rx), count: Mutex::new(0) }),
        Box::new(|| UNIX_EPOCH), Box::new(move |job| saved.lock().unwrap().push_back(job)),
    );
    (loop_, jobs, events, release)
}
fn throttled(step: ManagerLaneStep) -> ManagerLaneCheck {
    ManagerLaneCheck { outcome: ManagerLaneOutcome::Failed(ManagerLaneError::Throttled { retry_after_seconds: Some(1) }), failed_step: Some(step), server_verified: false }
}
#[test]
fn unverified_finish_refusal_stops_automatic_checks() {
    let (loop_, jobs, events, release) = harness();
    loop_.start();
    let job = jobs.lock().unwrap().pop_front().unwrap();
    let thread = std::thread::spawn(job);
    assert_eq!(events.recv().unwrap(), "check");
    assert_eq!(events.recv().unwrap(), "sleep:1:5");
    loop_.record_user_check(throttled(ManagerLaneStep::Finish));
    assert!(!loop_.latest().automatic);
    assert_eq!(loop_.latest().outcome, Some(ManagerLaneOutcome::Failed(ManagerLaneError::Throttled { retry_after_seconds: Some(1) })));
    assert_eq!(loop_.loop_launches(), 1);
    release.send(()).unwrap();
    assert_eq!(events.recv().unwrap(), "cancel:1");
    thread.join().unwrap();
    assert!(jobs.lock().unwrap().is_empty());
    loop_.stop();
}
#[test]
fn start_refusal_rearms_automatic_checks() {
    let (loop_, jobs, events, release) = harness();
    loop_.start();
    let job = jobs.lock().unwrap().pop_front().unwrap();
    let first = std::thread::spawn(job);
    assert_eq!(events.recv().unwrap(), "check");
    assert_eq!(events.recv().unwrap(), "sleep:1:5");
    loop_.record_user_check(throttled(ManagerLaneStep::Start));
    assert!(loop_.latest().automatic);
    assert_eq!(loop_.latest().outcome, Some(ManagerLaneOutcome::Failed(ManagerLaneError::Throttled { retry_after_seconds: Some(1) })));
    assert_eq!(loop_.loop_launches(), 2);
    release.send(()).unwrap();
    assert_eq!(events.recv().unwrap(), "cancel:1");
    first.join().unwrap();
    let job = jobs.lock().unwrap().pop_front().unwrap();
    let second = std::thread::spawn(job);
    assert_eq!(events.recv().unwrap(), "sleep:2:5");
    loop_.stop();
    release.send(()).unwrap();
    assert_eq!(events.recv().unwrap(), "cancel:2");
    second.join().unwrap();
}
