use std::collections::VecDeque;
use std::sync::{mpsc, Arc, Mutex};
use std::time::UNIX_EPOCH;
use moot_mgr::manager_lane::{KeepAliveCancel, KeepAliveSleeper, ManagerLaneCheck, ManagerLaneKeepAlive, ManagerLaneOutcome};

type Jobs = Arc<Mutex<VecDeque<Box<dyn FnOnce() + Send>>>>;

struct ParkingSleeper {
    events: mpsc::Sender<String>,
    releases: Mutex<mpsc::Receiver<()>>,
    count: Mutex<usize>,
}
impl KeepAliveSleeper for ParkingSleeper {
    fn sleep(&self, seconds: u64, cancel: &KeepAliveCancel) -> bool {
        let index = { let mut count = self.count.lock().unwrap(); *count += 1; *count };
        self.events.send(format!("sleep:{index}:{seconds}")).unwrap();
        if index == 3 { return false; }
        self.releases.lock().unwrap().recv().unwrap();
        if cancel.is_cancelled() {
            self.events.send(format!("cancel:{index}")).unwrap();
            return false;
        }
        true
    }
}

#[test]
fn record_cancels_sleeping_loop_and_rearms_once() {
    let (events_tx, events_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let jobs: Jobs = Arc::new(Mutex::new(VecDeque::new()));
    let saved = jobs.clone();
    let checks = events_tx.clone();
    let keep_alive = ManagerLaneKeepAlive::new(
        Box::new(move || { checks.send("check".into()).unwrap(); ManagerLaneCheck { outcome: ManagerLaneOutcome::Connected, failed_step: None, server_verified: true } }),
        Box::new(ParkingSleeper { events: events_tx, releases: Mutex::new(release_rx), count: Mutex::new(0) }),
        Box::new(|| UNIX_EPOCH), Box::new(move |job| saved.lock().unwrap().push_back(job)),
    );
    keep_alive.start();
    let first = jobs.lock().unwrap().pop_front().unwrap();
    let first_thread = std::thread::spawn(first);
    assert_eq!(events_rx.recv().unwrap(), "check");
    assert_eq!(events_rx.recv().unwrap(), "sleep:1:5");
    keep_alive.record_user_check(ManagerLaneCheck::from_last_step(ManagerLaneOutcome::Connected, None));
    assert_eq!(keep_alive.loop_launches(), 2);
    release_tx.send(()).unwrap();
    assert_eq!(events_rx.recv().unwrap(), "cancel:1");
    first_thread.join().unwrap();
    let second = jobs.lock().unwrap().pop_front().unwrap();
    let second_thread = std::thread::spawn(second);
    assert_eq!(events_rx.recv().unwrap(), "sleep:2:5");
    release_tx.send(()).unwrap();
    assert_eq!(events_rx.recv().unwrap(), "check");
    assert_eq!(events_rx.recv().unwrap(), "sleep:3:5");
    second_thread.join().unwrap();
    assert_eq!(keep_alive.loop_launches(), 2);
    keep_alive.stop();
}
