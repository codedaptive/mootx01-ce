// codechi:test zit
use std::sync::Arc;
use std::time::Duration;

use serving_lib::ConcurrencyGate;

use super::monitor_fixture::{failure, MonitorFixture};

#[test]
fn gate_shed_past_bound_reports_through_installed_monitor() {
    let fixture = MonitorFixture::new();
    let gate = ConcurrencyGate::new(1, 0);
    assert!(gate.install_liveness_monitor(Arc::clone(&fixture.monitor)));
    assert!(gate.try_acquire());
    assert!(!gate.try_enqueue());
    fixture.at(Duration::from_secs(900));
    assert!(!gate.try_enqueue());
    assert_eq!(fixture.reported(), vec![failure(900, 1, 0)]);
    gate.release();
}

#[test]
fn gate_release_closes_stall() {
    let fixture = MonitorFixture::new();
    let gate = ConcurrencyGate::new(1, 0);
    assert!(gate.install_liveness_monitor(Arc::clone(&fixture.monitor)));
    assert!(gate.try_acquire());
    assert!(!gate.try_enqueue());
    gate.release();
    fixture.at(Duration::from_secs(900));
    fixture.monitor.gate_shed(1, 0);
    assert_eq!(fixture.reported().len(), 0);
    assert!(gate.try_acquire());
    assert!(!gate.try_enqueue());
    fixture.at(Duration::from_secs(1700));
    assert!(!gate.try_enqueue());
    assert_eq!(fixture.reported().len(), 0);
    gate.release();
}

#[test]
fn second_install_is_refused() {
    let first = MonitorFixture::new();
    let second = MonitorFixture::new();
    let gate = ConcurrencyGate::new(1, 0);
    assert!(gate.liveness_monitor().is_none());
    assert!(gate.install_liveness_monitor(Arc::clone(&first.monitor)));
    assert!(!gate.install_liveness_monitor(Arc::clone(&second.monitor)));
    let installed = gate.liveness_monitor().expect("the first monitor stays installed");
    assert!(Arc::ptr_eq(installed, &first.monitor));
    assert!(gate.try_acquire());
    assert!(!gate.try_enqueue());
    first.at(Duration::from_secs(900));
    second.at(Duration::from_secs(900));
    assert!(!gate.try_enqueue());
    assert_eq!(first.reported(), vec![failure(900, 1, 0)]);
    assert_eq!(second.reported().len(), 0);
    gate.release();
}
