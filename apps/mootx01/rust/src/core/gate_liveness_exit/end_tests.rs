// codechi:test rit
use serving_lib::GateLivenessFailure;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[test]
fn exit_code_is_restart_code() {
    assert_eq!(crate::exit::GATE_LIVENESS, 75);
}

#[test]
fn end_logs_reports_removes_and_terminates_in_order() {
    let events = Arc::new(Mutex::new(Vec::<String>::new()));
    let effects = crate::core::gate_liveness_exit::Effects {
        hand_off: Arc::new(|_| {}),
        log: { let events = events.clone(); Arc::new(move |line| events.lock().unwrap().push(format!("log: {line}"))) },
        write_report: { let events = events.clone(); Arc::new(move |line| events.lock().unwrap().push(format!("report: {line}"))) },
        remove_file: { let events = events.clone(); Arc::new(move |path: &Path| events.lock().unwrap().push(format!("remove: {}", path.display()))) },
        terminate: { let events = events.clone(); Arc::new(move |code| events.lock().unwrap().push(format!("terminate: {code}"))) },
    };
    crate::core::gate_liveness_exit::end(
        &GateLivenessFailure { bound: Duration::from_secs(900), stalled_for: Duration::from_secs(912), max_concurrent: 64, max_queued: 256 },
        &crate::core::gate_liveness_exit::Configuration { host: "h".into(), markers: vec![PathBuf::from("/markers/first"), PathBuf::from("/markers/second")] },
        &effects,
    );
    assert_eq!(*events.lock().unwrap(), [
        "log: h fatal: gate-liveness: no request completed for 912s with the request gate full (bound 900s, maxConcurrent 64, maxQueued 256); exiting 75 so launchd restarts it",
        r#"report: {"mode":"resident","moduleDigest":"a56fd01ae293596aebea33edd058efc0eef55ab805e3718df6b40c0a4a90ddca","outcome":"gate-liveness-exit","reason":"gate-liveness: no request completed for 912s with the request gate full (bound 900s, maxConcurrent 64, maxQueued 256)"}"#,
        "remove: /markers/first", "remove: /markers/second", "terminate: 75",
    ]);
}

#[test]
fn end_without_markers_still_reports_and_terminates() {
    let events = Arc::new(Mutex::new(Vec::<String>::new()));
    let effects = crate::core::gate_liveness_exit::Effects {
        hand_off: Arc::new(|_| {}),
        log: { let events = events.clone(); Arc::new(move |line| events.lock().unwrap().push(format!("log: {line}"))) },
        write_report: { let events = events.clone(); Arc::new(move |line| events.lock().unwrap().push(format!("report: {line}"))) },
        remove_file: { let events = events.clone(); Arc::new(move |path: &Path| events.lock().unwrap().push(format!("remove: {}", path.display()))) },
        terminate: { let events = events.clone(); Arc::new(move |code| events.lock().unwrap().push(format!("terminate: {code}"))) },
    };
    crate::core::gate_liveness_exit::end(
        &GateLivenessFailure { bound: Duration::from_secs(900), stalled_for: Duration::from_secs(912), max_concurrent: 64, max_queued: 256 },
        &crate::core::gate_liveness_exit::Configuration { host: "h".into(), markers: vec![] },
        &effects,
    );
    assert_eq!(*events.lock().unwrap(), [
        "log: h fatal: gate-liveness: no request completed for 912s with the request gate full (bound 900s, maxConcurrent 64, maxQueued 256); exiting 75 so launchd restarts it",
        r#"report: {"mode":"resident","moduleDigest":"a56fd01ae293596aebea33edd058efc0eef55ab805e3718df6b40c0a4a90ddca","outcome":"gate-liveness-exit","reason":"gate-liveness: no request completed for 912s with the request gate full (bound 900s, maxConcurrent 64, maxQueued 256)"}"#,
        "terminate: 75",
    ]);
}

#[test]
fn failed_report_does_not_prevent_marker_removal_or_exit() {
    let events = Arc::new(Mutex::new(Vec::<String>::new()));
    let effects = crate::core::gate_liveness_exit::Effects::live(
        |_| {},
        { let events = events.clone(); move |line: &str| events.lock().unwrap().push(line.into()) },
        |_| Err(io::Error::other("closed stdout")),
        { let events = events.clone(); move |path: &Path| { events.lock().unwrap().push(format!("remove {}", path.display())); Ok(()) } },
        { let events = events.clone(); move |code| events.lock().unwrap().push(format!("exit {code}")) },
    );
    crate::core::gate_liveness_exit::end(
        &GateLivenessFailure { bound: Duration::from_secs(900), stalled_for: Duration::from_secs(930), max_concurrent: 1, max_queued: 0 },
        &crate::core::gate_liveness_exit::Configuration { host: "h".into(), markers: vec![PathBuf::from("/markers/one"), PathBuf::from("/markers/two")] },
        &effects,
    );
    assert_eq!(*events.lock().unwrap(), [
        "h fatal: gate-liveness: no request completed for 930s with the request gate full (bound 900s, maxConcurrent 1, maxQueued 0); exiting 75 so launchd restarts it",
        "gate-liveness: last-exit report not written: closed stdout",
        "remove /markers/one", "remove /markers/two", "exit 75",
    ]);
}
