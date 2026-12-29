// codechi:test rit
//! The reporter is a process-wide OnceLock, so each test needs a fresh child.

use std::time::Duration;

use aria_mcp::http_server::install_gate_liveness_reporter;
use serving_lib::GateLivenessFailure;

#[test]
fn http_gates_from_env_installs_the_reporters_monitor_on_the_normal_gate() {
    if crate::reexec::run_in_child() {
        return;
    }

    fn reporter(_: GateLivenessFailure) {}
    assert!(install_gate_liveness_reporter(reporter));
    let gates = aria_mcp::http_server::test_seams::http_gates_from_env();
    assert_eq!(
        gates.normal.liveness_monitor().unwrap().bound(),
        Duration::from_secs(900)
    );
    assert!(gates.sse.liveness_monitor().is_none());
}

#[test]
fn http_gates_from_env_installs_no_monitor_without_a_reporter() {
    if crate::reexec::run_in_child() {
        return;
    }

    let gates = aria_mcp::http_server::test_seams::http_gates_from_env();
    assert!(gates.normal.liveness_monitor().is_none());
    assert!(gates.sse.liveness_monitor().is_none());
}
