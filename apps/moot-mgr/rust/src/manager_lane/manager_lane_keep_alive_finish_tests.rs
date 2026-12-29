// codechi:test zit
use std::sync::{Arc, Mutex};
use std::time::UNIX_EPOCH;
use super::manager_lane_check::ManagerLaneCheck;
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_keep_alive::{KeepAliveCancel, KeepAliveSleeper, ManagerLaneKeepAlive};
use super::manager_lane_outcome::ManagerLaneOutcome;
use super::manager_lane_step::ManagerLaneStep;

struct Sleeper(Arc<Mutex<Vec<&'static str>>>);
impl KeepAliveSleeper for Sleeper {
    fn sleep(&self, _: u64, _: &KeepAliveCancel) -> bool { self.0.lock().unwrap().push("sleep"); false }
}
#[test]
fn unverified_finish_stops_without_another_proof() {
    let events = Arc::new(Mutex::new(vec![]));
    let checks = events.clone();
    let keep_alive = ManagerLaneKeepAlive::new(
        Box::new(move || { checks.lock().unwrap().push("check"); ManagerLaneCheck { outcome: ManagerLaneOutcome::Failed(ManagerLaneError::Throttled { retry_after_seconds: Some(1) }), failed_step: Some(ManagerLaneStep::Finish), server_verified: false } }),
        Box::new(Sleeper(events.clone())), Box::new(|| UNIX_EPOCH), Box::new(|_| {}),
    );
    keep_alive.run(None);
    assert_eq!(*events.lock().unwrap(), ["check"]);
    assert_eq!(keep_alive.latest().outcome, Some(ManagerLaneOutcome::Failed(ManagerLaneError::Throttled { retry_after_seconds: Some(1) })));
    assert!(!keep_alive.latest().automatic);
}
