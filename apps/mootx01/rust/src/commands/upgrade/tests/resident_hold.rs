// codechi:test zit
use super::daemon_test_support::RecordingDaemon;

#[test]
fn hold_quiesces_once_around_the_sequence() {
    let daemon = RecordingDaemon::new(true, true);
    let steps = std::cell::RefCell::new(Vec::new());
    let out = super::hold_resident_serving(true, None, &daemon, || {
        for step in ["schema", "kg_facts", "span encode"] {
            super::with_resident_serving(true, None, step, &daemon, || steps.borrow_mut().push(step));
        }
        steps.borrow().len()
    });
    assert_eq!(out, Some(3));
    assert_eq!(*steps.borrow(), vec!["schema", "kg_facts", "span encode"]);
    assert_eq!(daemon.calls(), vec!["is_running", "stop", "start"], "one stop and one start for the whole sequence");
}

#[test]
fn hold_that_cannot_stop_runs_nothing() {
    let daemon = RecordingDaemon::new(true, false);
    let ran = std::cell::Cell::new(false);
    let out = super::hold_resident_serving(true, None, &daemon, || { ran.set(true); 1 });
    assert_eq!(out, None);
    assert!(!ran.get());
    assert_eq!(daemon.calls(), vec!["is_running", "stop"]);
}

#[test]
fn unserved_estate_runs_the_work_and_never_touches_the_daemon() {
    let daemon = RecordingDaemon::new(true, true);
    let ran = std::cell::Cell::new(false);
    let out = super::with_resident_serving(false, None, "kg_facts identity backfill", &daemon, || {
        ran.set(true);
        7
    });
    assert_eq!(out, Some(7));
    assert!(ran.get());
    assert!(daemon.calls().is_empty(), "an estate nobody serves must not touch the daemon");
}

#[test]
fn served_estate_stops_then_restarts_a_running_daemon() {
    let daemon = RecordingDaemon::new(true, true);
    let out = super::with_resident_serving(true, None, "schema upgrade", &daemon, || true);
    assert_eq!(out, Some(true));
    assert_eq!(daemon.calls(), vec!["is_running", "stop", "start"]);
}

#[test]
fn failed_work_still_restarts_the_daemon() {
    let daemon = RecordingDaemon::new(true, true);
    let out = super::with_resident_serving(true, None, "shared-content reclaim", &daemon, || false);
    assert_eq!(out, Some(false));
    assert_eq!(daemon.calls(), vec!["is_running", "stop", "start"]);
}

#[test]
fn served_estate_with_daemon_down_never_starts_one() {
    let daemon = RecordingDaemon::new(false, true);
    let out = super::with_resident_serving(true, None, "span encode", &daemon, || true);
    assert_eq!(out, Some(true));
    assert_eq!(daemon.calls(), vec!["is_running"]);
}

#[test]
fn daemon_that_will_not_stop_skips_the_work() {
    let daemon = RecordingDaemon::new(true, false);
    let ran = std::cell::Cell::new(false);
    let out = super::with_resident_serving(true, None, "kg_facts identity backfill", &daemon, || {
        ran.set(true);
        true
    });
    assert_eq!(out, None);
    assert!(!ran.get(), "the work must not run when the daemon will not stop");
    assert_eq!(daemon.calls(), vec!["is_running", "stop"]);
}

#[test]
fn no_daemon_control_is_never_running_and_always_succeeds() {
    use super::DaemonControl;
    assert!(!super::NoDaemon.is_running());
    assert!(super::NoDaemon.stop());
    assert!(super::NoDaemon.start());
}
