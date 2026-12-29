use std::sync::{mpsc, Arc, Mutex};
use std::time::UNIX_EPOCH;
use moot_mgr::manager_lane::{KeepAliveCancel, KeepAliveSleeper, ManagerLaneCheck, ManagerLaneError, ManagerLaneKeepAlive, ManagerLaneKeepAliveStatus, ManagerLaneKeepAliveStep, ManagerLaneOutcome};

struct NeverSleep;
impl KeepAliveSleeper for NeverSleep {
    fn sleep(&self, _: u64, _: &KeepAliveCancel) -> bool { panic!("tick must not sleep") }
}

#[test]
fn user_record_supersedes_in_flight_check() {
    let (started_tx, started_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let release = Mutex::new(release_rx);
    let keep_alive = ManagerLaneKeepAlive::new(
        Box::new(move || { started_tx.send(()).unwrap(); release.lock().unwrap().recv().unwrap(); ManagerLaneCheck { outcome: ManagerLaneOutcome::Failed(ManagerLaneError::DaemonNotVerified), failed_step: None, server_verified: false } }),
        Box::new(NeverSleep), Box::new(|| UNIX_EPOCH), Box::new(|_| {}),
    );
    let ticking = Arc::clone(&keep_alive);
    let task = std::thread::spawn(move || ticking.tick());
    started_rx.recv().unwrap();
    keep_alive.record_user_check(ManagerLaneCheck::from_last_step(ManagerLaneOutcome::Connected, None));
    release_tx.send(()).unwrap();
    assert_eq!(task.join().unwrap(), ManagerLaneKeepAliveStep::Stop);
    assert_eq!(keep_alive.latest(), ManagerLaneKeepAliveStatus { outcome: Some(ManagerLaneOutcome::Connected), checked_at: Some(UNIX_EPOCH), automatic: true });
}
