// codechi:test zit
use std::time::Duration;

use serving_lib::GateLivenessMonitor;

use super::monitor_fixture::{failure, MonitorFixture};

#[test]
fn full_gate_with_no_completion_reports_once_past_bound() {
    let fixture = MonitorFixture::new();
    assert_eq!(GateLivenessMonitor::DEFAULT_BOUND, Duration::from_secs(900));
    assert_eq!(fixture.monitor.bound(), Duration::from_secs(900));
    fixture.monitor.gate_shed(3, 7);
    fixture.at(Duration::from_secs(900));
    fixture.monitor.gate_shed(3, 7);
    assert_eq!(fixture.reported(), vec![failure(900, 3, 7)]);
    fixture.at(Duration::from_secs(901));
    fixture.monitor.gate_shed(3, 7);
    fixture.at(Duration::from_secs(5000));
    fixture.monitor.gate_shed(3, 7);
    assert_eq!(fixture.reported().len(), 1);
}

#[test]
fn full_gate_just_under_bound_does_not_report() {
    let fixture = MonitorFixture::new();
    fixture.monitor.gate_shed(3, 7);
    fixture.at(Duration::from_millis(899_999));
    fixture.monitor.gate_shed(3, 7);
    assert_eq!(fixture.reported().len(), 0);
}

#[test]
fn full_gate_that_keeps_completing_never_reports() {
    let fixture = MonitorFixture::new();
    fixture.monitor.gate_shed(3, 7);
    fixture.at(Duration::from_secs(600));
    fixture.monitor.request_completed();
    fixture.at(Duration::from_secs(700));
    fixture.monitor.gate_shed(3, 7);
    fixture.at(Duration::from_secs(1300));
    fixture.monitor.request_completed();
    fixture.at(Duration::from_secs(1400));
    fixture.monitor.gate_shed(3, 7);
    fixture.at(Duration::from_secs(1600));
    fixture.monitor.gate_shed(3, 7);
    assert_eq!(fixture.reported().len(), 0);
}

#[test]
fn gate_that_is_not_full_never_reports() {
    let fixture = MonitorFixture::new();
    fixture.monitor.gate_admitted();
    fixture.at(Duration::from_secs(5000));
    fixture.monitor.request_completed();
    fixture.at(Duration::from_secs(10000));
    fixture.monitor.gate_admitted();
    assert_eq!(fixture.reported().len(), 0);
}

#[test]
fn new_stall_after_recovery_reports_again() {
    let fixture = MonitorFixture::new();
    fixture.monitor.gate_shed(3, 7);
    fixture.at(Duration::from_secs(900));
    fixture.monitor.gate_shed(3, 7);
    assert_eq!(fixture.reported(), vec![failure(900, 3, 7)]);
    fixture.monitor.request_completed();
    fixture.at(Duration::from_secs(1000));
    fixture.monitor.gate_shed(3, 1);
    fixture.at(Duration::from_secs(1950));
    fixture.monitor.gate_shed(3, 1);
    assert_eq!(fixture.reported(), vec![failure(900, 3, 7), failure(950, 3, 1)]);
    fixture.monitor.gate_admitted();
    fixture.at(Duration::from_secs(2000));
    fixture.monitor.gate_shed(3, 7);
    fixture.at(Duration::from_secs(2500));
    fixture.monitor.gate_admitted();
    fixture.at(Duration::from_secs(2900));
    fixture.monitor.gate_shed(3, 7);
    fixture.at(Duration::from_secs(3000));
    fixture.monitor.gate_shed(3, 7);
    assert_eq!(fixture.reported().len(), 2);
}
