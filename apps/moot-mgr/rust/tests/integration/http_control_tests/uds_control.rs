//! The UDS control channel: delayed and stalled clients, verbs without a token, and the 0600 socket.
// Test file: over 150 lines, under the 300-line limit for test files (small-files rule 4).

use std::io::{Read, Write};
use std::os::unix::net::UnixStream;

use moot_mgr::manager_config::ManagerConfig;
use moot_mgr::resident_host::{ResidentHost, ResidentHostConfig};

use super::support::{get, scratch_dir, uds_control, NOW, TOKEN};
use crate::common;

// ───────────────────────── UDS control channel ─────────────────────────────

/// A request line that arrives after the server has accepted the connection must
/// still be answered. The accepted stream has to block on read: on macOS an
/// accepted socket inherits the listener's O_NONBLOCK, and a read that finds no
/// bytes yet ends the request before the client has written the line.
#[test]
fn delayed_write_over_uds_is_answered() {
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

    let mut stream = UnixStream::connect(&socket).expect("connect UDS");
    // No client read timeout (R-329 item 2): the read ends at the server's close, which
    // follows every request it serves. Its 2 s read window opens when serve starts,
    // after the accept and so after this connect; the write lands 250 ms after the
    // connect, inside the window unless this thread stalls for 1.75 s. A server
    // that accepted and never closed would hang this test, a regression the run's job
    // limit catches.
    // Wait so the server has accepted the connection and is reading; the line follows.
    std::thread::sleep(std::time::Duration::from_millis(250));
    let write_result = stream.write_all(b"/api/control/monitoring/on\n");
    let mut reply = String::new();
    let read_result = stream.read_to_string(&mut reply);
    let v: serde_json::Value = serde_json::from_str(&reply).unwrap_or_else(|e| {
        panic!(
            "delayed request got no JSON reply ({e}); reply={reply:?}, \
             write={write_result:?}, read={read_result:?}"
        )
    });
    assert_eq!(
        v["ok"],
        serde_json::Value::Bool(true),
        "delayed monitoring/on must be applied: {v}"
    );
    assert!(
        v["detail"].as_str().unwrap_or("").contains("monitoring: ON"),
        "detail must report monitoring ON: {v}"
    );

    // The monitoring flag is set on the read surface too: /api/config reports it.
    let (_s, config) = get(port, "/api/config");
    assert!(config.contains("\"monitoringEnabled\":true"), "config: {config}");
    host.stop();
}

/// A client that has not completed its line by the server's read deadline (2 s
/// from accept) is dropped with no reply, and the channel then serves the next
/// client. The 30 s client watchdogs leave room beyond that deadline for scheduling;
/// a server that never drops the stalled client still fails instead of hanging.
#[test]
fn stalled_client_is_dropped_and_next_is_served() {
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

    // Client A sends a partial line with no newline, then stalls.
    // Its write result is ignored: if the server has already dropped A the write
    // fails, and the checks at the end still require that A receives no bytes.
    let mut stalled = UnixStream::connect(&socket).expect("connect stalled UDS");
    stalled.set_read_timeout(Some(std::time::Duration::from_secs(30))).unwrap();
    let _ = stalled.write_all(b"/api/control/monitoring/on");

    // Client B connects while A is still held and sends a complete line.
    let mut next = UnixStream::connect(&socket).expect("connect next UDS");
    next.set_read_timeout(Some(std::time::Duration::from_secs(30))).unwrap();
    next.write_all(b"/api/control/monitoring/on\n").expect("write next request");
    let mut next_reply = String::new();
    next.read_to_string(&mut next_reply)
        .expect("next client must get a reply, not a timeout");
    let v: serde_json::Value = serde_json::from_str(&next_reply).unwrap_or_else(|e| {
        panic!("next client got no JSON reply ({e}); reply={next_reply:?}")
    });
    assert_eq!(
        v["ok"],
        serde_json::Value::Bool(true),
        "next client must be served after the stalled one: {v}"
    );

    // Client A must see EOF with no response bytes, not a timeout.
    let mut stalled_reply = Vec::new();
    let stalled_read = stalled.read_to_end(&mut stalled_reply);
    assert!(stalled_read.is_ok(), "stalled client must see EOF, not an error: {stalled_read:?}");
    assert!(
        stalled_reply.is_empty(),
        "stalled client must get no reply, got {:?}",
        String::from_utf8_lossy(&stalled_reply)
    );
    host.stop();
}

#[test]
fn uds_control_applies_verbs_without_a_token() {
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

    // The UDS needs NO token (the 0600 socket perms are the gate). monitoring/on.
    let reply = uds_control(&socket, "/api/control/monitoring/on");
    assert!(reply.contains("\"ok\":true"));
    assert!(reply.contains("monitoring: ON"));

    // retention with a JSON body after a tab.
    let reply = uds_control(&socket, "/api/control/retention\t{\"seconds\":3600}");
    assert!(reply.contains("\"ok\":true"));
    assert!(reply.contains("retention: 3600s"));

    // Unknown verb → ok:false.
    let reply = uds_control(&socket, "/api/control/bogus");
    assert!(reply.contains("\"ok\":false"));

    host.stop();
}

#[test]
fn uds_socket_is_owner_only_0600() {
    use std::os::unix::fs::PermissionsExt;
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
    let perms = std::fs::metadata(&socket).unwrap().permissions();
    // The low 9 mode bits must be exactly 0600 (owner rw, no group/other).
    assert_eq!(perms.mode() & 0o777, 0o600);
    host.stop();
}
