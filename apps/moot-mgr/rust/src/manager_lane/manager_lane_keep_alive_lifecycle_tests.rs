// codechi:test zit
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_check::ManagerLaneCheck;
use super::manager_lane_keep_alive_tests_support::{make_loop, Probe};
use super::manager_lane_outcome::ManagerLaneOutcome;

#[test]
fn user_record_rearms_after_policy_stop() {
    let probe = Probe::new(vec![ManagerLaneOutcome::Failed(ManagerLaneError::DaemonNotVerified); 2], 2);
    let (keep_alive, jobs) = make_loop(probe.clone());
    keep_alive.start();
    jobs.lock().unwrap().pop_front().unwrap()();
    assert!(!keep_alive.latest().automatic);
    keep_alive.record_user_check(ManagerLaneCheck::from_last_step(ManagerLaneOutcome::Connected, None));
    assert_eq!(keep_alive.loop_launches(), 2);
    jobs.lock().unwrap().pop_front().unwrap()();
    assert_eq!(*probe.events.lock().unwrap(), ["check", "sleep:5", "check"]);
}

#[test]
fn explicit_stop_prevents_record_rearming() {
    let probe = Probe::new(vec![ManagerLaneOutcome::Connected], 1);
    let (keep_alive, jobs) = make_loop(probe);
    keep_alive.start();
    keep_alive.stop();
    keep_alive.record_user_check(ManagerLaneCheck::from_last_step(ManagerLaneOutcome::Connected, None));
    assert_eq!(keep_alive.latest().outcome, Some(ManagerLaneOutcome::Connected));
    assert_eq!(keep_alive.loop_launches(), 1);
    assert_eq!(jobs.lock().unwrap().len(), 1);
}
