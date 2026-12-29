// codechi:test zit
use std::time::UNIX_EPOCH;
use super::manager_lane_error::ManagerLaneError;
use super::manager_lane_keep_alive_status::ManagerLaneKeepAliveStatus;
use super::manager_lane_keep_alive_tests_support::{make_loop, Probe};
use super::manager_lane_outcome::ManagerLaneOutcome;

#[test]
fn cadence_checks_before_sleeping() {
    let probe = Probe::new(vec![ManagerLaneOutcome::Connected; 3], 3);
    let (keep_alive, _) = make_loop(probe.clone());
    keep_alive.run(None);
    assert_eq!(*probe.events.lock().unwrap(), ["check", "sleep:5", "check", "sleep:5", "check", "sleep:5"]);
    assert_eq!(keep_alive.latest(), ManagerLaneKeepAliveStatus { outcome: Some(ManagerLaneOutcome::Connected), checked_at: Some(UNIX_EPOCH), automatic: true });
}
#[test]
fn daemon_not_verified_stops_without_sleeping() {
    let probe = Probe::new(vec![ManagerLaneOutcome::Failed(ManagerLaneError::DaemonNotVerified)], 1);
    let (keep_alive, _) = make_loop(probe.clone());
    keep_alive.run(None);
    assert_eq!(*probe.events.lock().unwrap(), ["check"]);
    assert_eq!(keep_alive.latest(), ManagerLaneKeepAliveStatus { outcome: Some(ManagerLaneOutcome::Failed(ManagerLaneError::DaemonNotVerified)), checked_at: Some(UNIX_EPOCH), automatic: false });
}
#[test]
fn retry_after_is_honored() {
    for (error, wait) in [(ManagerLaneError::Throttled { retry_after_seconds: Some(30) }, "sleep:30"), (ManagerLaneError::Busy { retry_after_seconds: Some(12) }, "sleep:12")] {
        let probe = Probe::new(vec![ManagerLaneOutcome::Failed(error)], 1);
        let (keep_alive, _) = make_loop(probe.clone());
        keep_alive.run(None);
        assert_eq!(*probe.events.lock().unwrap(), ["check", wait]);
    }
}
#[test]
fn daemon_down_continues_until_connected() {
    let probe = Probe::new(vec![ManagerLaneOutcome::Failed(ManagerLaneError::LaneNotRunning), ManagerLaneOutcome::Failed(ManagerLaneError::Unreachable), ManagerLaneOutcome::Connected], 3);
    let (keep_alive, _) = make_loop(probe.clone());
    keep_alive.run(None);
    assert_eq!(*probe.events.lock().unwrap(), ["check", "sleep:5", "check", "sleep:5", "check", "sleep:5"]);
    assert_eq!(keep_alive.latest().outcome, Some(ManagerLaneOutcome::Connected));
    assert!(keep_alive.latest().automatic);
}
#[test]
fn needs_password_continues() {
    let probe = Probe::new(vec![ManagerLaneOutcome::NeedsPassword, ManagerLaneOutcome::Connected], 2);
    let (keep_alive, _) = make_loop(probe.clone());
    keep_alive.run(None);
    assert_eq!(*probe.events.lock().unwrap(), ["check", "sleep:5", "check", "sleep:5"]);
    assert!(keep_alive.latest().automatic);
}
#[test]
fn initial_status_and_record_before_start() {
    let probe = Probe::new(vec![ManagerLaneOutcome::Connected], 1);
    let (keep_alive, jobs) = make_loop(probe.clone());
    assert_eq!(keep_alive.latest(), ManagerLaneKeepAliveStatus { outcome: None, checked_at: None, automatic: true });
    keep_alive.record_user_check(super::manager_lane_check::ManagerLaneCheck::from_last_step(ManagerLaneOutcome::NeedsPassword, None));
    assert_eq!(keep_alive.latest(), ManagerLaneKeepAliveStatus { outcome: Some(ManagerLaneOutcome::NeedsPassword), checked_at: Some(UNIX_EPOCH), automatic: true });
    assert!(probe.events.lock().unwrap().is_empty());
    assert!(jobs.lock().unwrap().is_empty());
}
