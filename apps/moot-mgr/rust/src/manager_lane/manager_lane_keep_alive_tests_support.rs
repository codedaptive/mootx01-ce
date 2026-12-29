use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::UNIX_EPOCH;
use super::manager_lane_keep_alive::{KeepAliveCancel, KeepAliveSleeper, ManagerLaneKeepAlive};
use super::manager_lane_outcome::ManagerLaneOutcome;
use super::manager_lane_check::ManagerLaneCheck;

pub(super) type Jobs = Arc<Mutex<VecDeque<Box<dyn FnOnce() + Send>>>>;
pub(super) struct Probe {
    pub(super) events: Mutex<Vec<String>>,
    outcomes: Mutex<VecDeque<ManagerLaneOutcome>>,
    sleeps: Mutex<usize>,
    stop_after: usize,
}
impl Probe {
    pub(super) fn new(outcomes: Vec<ManagerLaneOutcome>, stop_after: usize) -> Arc<Self> {
        Arc::new(Self { events: Mutex::new(vec![]), outcomes: Mutex::new(outcomes.into()), sleeps: Mutex::new(0), stop_after })
    }
    pub(super) fn check(&self) -> ManagerLaneOutcome {
        self.events.lock().unwrap().push("check".into());
        self.outcomes.lock().unwrap().pop_front().unwrap()
    }
}
struct Sleeper(Arc<Probe>);
impl KeepAliveSleeper for Sleeper {
    fn sleep(&self, seconds: u64, cancel: &KeepAliveCancel) -> bool {
        self.0.events.lock().unwrap().push(format!("sleep:{seconds}"));
        let mut count = self.0.sleeps.lock().unwrap();
        *count += 1;
        *count < self.0.stop_after && !cancel.is_cancelled()
    }
}
pub(super) fn make_loop(probe: Arc<Probe>) -> (Arc<ManagerLaneKeepAlive>, Jobs) {
    let jobs: Jobs = Arc::new(Mutex::new(VecDeque::new()));
    let saved = jobs.clone();
    let checked = probe.clone();
    let keep_alive = ManagerLaneKeepAlive::new(
        Box::new(move || ManagerLaneCheck { outcome: checked.check(), failed_step: None, server_verified: false }), Box::new(Sleeper(probe)), Box::new(|| UNIX_EPOCH),
        Box::new(move |job| saved.lock().unwrap().push_back(job)),
    );
    (keep_alive, jobs)
}
