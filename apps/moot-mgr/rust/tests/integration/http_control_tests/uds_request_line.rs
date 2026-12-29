//! UDS request lines the server must not decode leniently: a UTF-8 BOM, and non-UTF-8 bytes.

use moot_mgr::manager_config::ManagerConfig;
use moot_mgr::resident_host::{ResidentHost, ResidentHostConfig};

use super::support::{get, scratch_dir, started_uds_host, uds_control, uds_raw_control, NOW, TOKEN};
use crate::common;

/// K-621 (Swift `ControlChannel.readLine` parity): a UTF-8 byte-order mark before a verb
/// is kept, not stripped. The line is valid UTF-8 with U+FEFF in front, so its path is
/// unknown: the reply is `ok:false` (a real reply, not a silent drop), the verb does not
/// run, and a later plain `monitoring/off` still applies. `str::trim` does not remove
/// U+FEFF (it is not White_Space), which is why the BOM survives to the verb table.
fn assert_bom_prefixed_verb_is_refused(bytes: &[u8], half_close: bool) {
    let (mut host, socket) = started_uds_host();
    // Stop both listeners even when an assertion unwinds, so a failed vector cannot
    // leave a resident host running while the rest of the test binary executes.
    struct StopHostOnDrop<'a>(&'a mut ResidentHost);
    impl Drop for StopHostOnDrop<'_> {
        fn drop(&mut self) {
            self.0.stop();
        }
    }
    let cleanup = StopHostOnDrop(&mut host);
    let host = &mut *cleanup.0;
    let port = host.bound_http_port();
    // A fresh store seeds monitoring ON, so the verb is the only thing that can turn it off.
    let (_s, before) = get(port, "/api/config");
    assert!(before.contains("\"monitoringEnabled\":true"), "monitoring must start ON: {before}");

    let reply = uds_raw_control(&socket, bytes, half_close);
    assert!(!reply.is_empty(), "a BOM-prefixed verb must get a reply, not a silent drop");
    let text = String::from_utf8_lossy(&reply).into_owned();
    let v: serde_json::Value = serde_json::from_str(text.trim_end())
        .unwrap_or_else(|e| panic!("reply is not JSON ({e}): {text:?}"));
    assert_eq!(v["ok"], serde_json::Value::Bool(false), "BOM-prefixed verb must be refused: {v}");
    assert!(
        v["detail"].as_str().unwrap_or("").contains("unknown control verb"),
        "BOM-prefixed verb must be refused as an unknown path: {v}"
    );

    let (_s, after) = get(port, "/api/config");
    assert!(after.contains("\"monitoringEnabled\":true"), "the BOM-prefixed verb must not run: {after}");

    let follow_up = uds_control(&socket, "/api/control/monitoring/off");
    assert!(follow_up.contains("\"ok\":true"), "plain monitoring/off must succeed: {follow_up}");
    let (_s, config) = get(port, "/api/config");
    assert!(config.contains("\"monitoringEnabled\":false"), "config: {config}");
    host.stop();
}

/// K-621, newline-terminated line: EF BB BF, then the verb, then LF.
#[test]
fn bom_prefixed_request_line_is_refused_as_unknown_verb() {
    assert_bom_prefixed_verb_is_refused(b"\xEF\xBB\xBF/api/control/monitoring/off\n", false);
}

/// K-621, unterminated line at EOF: EF BB BF, then the verb, then the client half-closes.
#[test]
fn bom_prefixed_request_at_eof_is_refused_as_unknown_verb() {
    assert_bom_prefixed_verb_is_refused(b"\xEF\xBB\xBF/api/control/monitoring/off", true);
}

/// K-565 (Swift `ControlChannel.readLine` parity): a non-UTF-8 request line gets no reply, runs no verb, and the channel still serves the next request.
#[test]
fn non_utf8_request_line_is_dropped_without_running_its_verb() {
    let dir = scratch_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let socket = common::control_socket_path("hc");
    let cfg = ResidentHostConfig::new(
        ManagerConfig::new(format!("{dir}/stats.sqlite"), 100_000, 3600),
        0,
        TOKEN,
        socket.clone(),
        format!("{dir}/estates"),
    );
    common::seed_install_key(&cfg);
    let mut host = ResidentHost::new(cfg, NOW);
    host.start().unwrap();
    let port = host.bound_http_port();

    // A fresh store seeds monitoring ON (ObserverSink store.rs seed), so monitoring/off
    // is the verb that changes state. The invalid byte sits in the body, which the
    // monitoring verb ignores: only the decode can stop the verb from running.
    let (_s, before) = get(port, "/api/config");
    assert!(before.contains("\"monitoringEnabled\":true"), "monitoring must start ON: {before}");

    // No wall-clock bound: time to EOF depends on test-run load, not on what ended
    // the request. The unit test `control_channel::tests::deadline::deadline_drops_a_non_utf8_line`
    // proves that the strict decode, not the 2 s read deadline, drops the line.
    let reply = uds_raw_control(&socket, b"/api/control/monitoring/off\t\xff\n", false);
    assert!(
        reply.is_empty(),
        "a non-UTF-8 request must get no reply, got {:?}",
        String::from_utf8_lossy(&reply)
    );
    let (_s, after) = get(port, "/api/config");
    assert!(after.contains("\"monitoringEnabled\":true"), "the verb must not run: {after}");

    // The channel is still accepting: a valid request is answered and applied.
    let follow_up = uds_control(&socket, "/api/control/monitoring/off");
    assert!(follow_up.contains("\"ok\":true"), "follow-up reply: {follow_up}");
    let (_s, config) = get(port, "/api/config");
    assert!(config.contains("\"monitoringEnabled\":false"), "config: {config}");
    host.stop();
}

/// K-565 (Swift `ControlChannel.readLine` parity): a non-UTF-8 request at EOF (no newline) gets no reply, runs no verb, and the channel still serves the next request.
#[test]
fn non_utf8_request_at_eof_is_dropped_without_running_its_verb() {
    let dir = scratch_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let socket = common::control_socket_path("hc");
    let cfg = ResidentHostConfig::new(
        ManagerConfig::new(format!("{dir}/stats.sqlite"), 100_000, 3600),
        0,
        TOKEN,
        socket.clone(),
        format!("{dir}/estates"),
    );
    common::seed_install_key(&cfg);
    let mut host = ResidentHost::new(cfg, NOW);
    host.start().unwrap();
    let port = host.bound_http_port();

    // Same setup as the newline case; the request has no newline and the client
    // half-closes, so the server's end of the line is EOF rather than a terminator.
    let (_s, before) = get(port, "/api/config");
    assert!(before.contains("\"monitoringEnabled\":true"), "monitoring must start ON: {before}");

    // No wall-clock bound, as in the newline case: time to EOF depends on test-run load.
    let reply = uds_raw_control(&socket, b"/api/control/monitoring/off\t\xff", true);
    assert!(
        reply.is_empty(),
        "a non-UTF-8 request at EOF must get no reply, got {:?}",
        String::from_utf8_lossy(&reply)
    );
    let (_s, after) = get(port, "/api/config");
    assert!(after.contains("\"monitoringEnabled\":true"), "the verb must not run: {after}");

    // The channel is still accepting: a valid request is answered and applied.
    let follow_up = uds_control(&socket, "/api/control/monitoring/off");
    assert!(follow_up.contains("\"ok\":true"), "follow-up reply: {follow_up}");
    let (_s, config) = get(port, "/api/config");
    assert!(config.contains("\"monitoringEnabled\":false"), "config: {config}");
    host.stop();
}
