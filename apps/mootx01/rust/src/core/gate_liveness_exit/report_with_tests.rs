// codechi:test rit
use serving_lib::GateLivenessFailure;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

#[test]
fn report_hands_off_before_any_step() {
    let events = Arc::new(Mutex::new(Vec::<String>::new()));
    let pending = Arc::new(Mutex::new(None::<Box<dyn FnOnce() + Send>>));
    let effects = crate::core::gate_liveness_exit::Effects {
        hand_off: { let pending = pending.clone(); Arc::new(move |work| *pending.lock().unwrap() = Some(work)) },
        log: { let events = events.clone(); Arc::new(move |line| events.lock().unwrap().push(format!("log: {line}"))) },
        write_report: { let events = events.clone(); Arc::new(move |line| events.lock().unwrap().push(format!("report: {line}"))) },
        remove_file: { let events = events.clone(); Arc::new(move |path: &Path| events.lock().unwrap().push(format!("remove: {}", path.display()))) },
        terminate: { let events = events.clone(); Arc::new(move |code| events.lock().unwrap().push(format!("terminate: {code}"))) },
    };
    crate::core::gate_liveness_exit::report_with(
        GateLivenessFailure { bound: Duration::from_secs(900), stalled_for: Duration::from_secs(912), max_concurrent: 64, max_queued: 256 },
        crate::core::gate_liveness_exit::Configuration { host: "h".into(), markers: vec![PathBuf::from("/markers/first"), PathBuf::from("/markers/second")] },
        effects,
    );
    assert!(events.lock().unwrap().is_empty());
    pending.lock().unwrap().take().unwrap()();
    assert_eq!(*events.lock().unwrap(), [
        "log: h fatal: gate-liveness: no request completed for 912s with the request gate full (bound 900s, maxConcurrent 64, maxQueued 256); exiting 75 so launchd restarts it",
        r#"report: {"mode":"resident","moduleDigest":"a56fd01ae293596aebea33edd058efc0eef55ab805e3718df6b40c0a4a90ddca","outcome":"gate-liveness-exit","reason":"gate-liveness: no request completed for 912s with the request gate full (bound 900s, maxConcurrent 64, maxQueued 256)"}"#,
        "remove: /markers/first", "remove: /markers/second", "terminate: 75",
    ]);
}
