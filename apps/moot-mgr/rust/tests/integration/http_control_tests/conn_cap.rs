//! The loopback connection cap: the gate itself, and 503 sheds through the real server.

use std::io::Write;
use std::net::TcpStream;

use moot_mgr::manager_config::ManagerConfig;
use moot_mgr::resident_host::{ResidentHost, ResidentHostConfig};

use super::support::{get, http_request_with_headers, scratch_dir, NOW, TOKEN};
use crate::common;

// ─────────────────────── concurrency cap ──────────────────────────

// These tests exercise the LoopbackConnGate directly and through the real HTTP
// server, confirming:
//   (a) connections beyond the cap are shed with HTTP 503 + Retry-After,
//   (b) a completed connection releases its slot so a new one is accepted,
//   (c) the accept loop itself never stalls (the gate is non-blocking on the
//       accept thread).
//
// Test isolation: cap=2 is used for the server-level tests so only three
// connections are needed — fast and deterministic. The gate unit test drives
// the gate internals directly without a real socket.

use moot_mgr::http_read_api::LoopbackConnGate;

/// Gate unit test: depth tracking and shed behaviour without a real server.
#[test]
fn conn_gate_tracks_depth_and_sheds_at_cap() {
    let gate = LoopbackConnGate::new_for_test(2);
    // Below cap: two enqueues succeed.
    assert!(gate.try_enqueue(), "first slot");
    assert!(gate.try_enqueue(), "second slot");
    assert_eq!(gate.current_depth(), 2);
    // At cap: third enqueue fails (shed path).
    assert!(!gate.try_enqueue(), "third should be shed — cap=2");
    assert_eq!(gate.current_depth(), 2, "depth unchanged after shed");
    // Release one slot; now a new enqueue succeeds.
    gate.release();
    assert_eq!(gate.current_depth(), 1);
    assert!(gate.try_enqueue(), "slot freed by release");
    assert_eq!(gate.current_depth(), 2);
    // Release all.
    gate.release();
    gate.release();
    assert_eq!(gate.current_depth(), 0);
}

/// Server-level test: connections beyond cap=2 are shed with HTTP 503.
/// Completing a connection frees a slot so the next one is accepted.
#[test]
fn excess_connections_are_shed_503() {
    // Build a host with cap=2 so we only need 3 connections.
    let dir = scratch_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let socket = common::control_socket_path("hc");
    let cfg = ResidentHostConfig::new(
        ManagerConfig::new(format!("{dir}/stats.sqlite"), 100_000, 3600),
        0,
        TOKEN,
        socket,
        format!("{dir}/estates"),
    );
    // Build the host with an explicit cap of 2 (test-only constructor).
    common::seed_install_key(&cfg);
    let mut host = ResidentHost::new_with_http_cap(cfg, NOW, 2);
    host.start().expect("host must start");
    let port = host.bound_http_port();

    // Open two connections and send only a partial HTTP request (no CRLF CRLF
    // terminator). The server's `read_request` blocks in the header-read loop
    // waiting for the end-of-headers marker, keeping the worker thread alive
    // and its gate slot occupied.
    let mut conn1 = TcpStream::connect(("127.0.0.1", port)).expect("conn1");
    conn1.write_all(b"GET /api/server HTTP/1.1\r\nHost: 127.0.0.1\r\n").unwrap();
    // Do NOT write the final \r\n — the server blocks reading headers.

    let mut conn2 = TcpStream::connect(("127.0.0.1", port)).expect("conn2");
    conn2.write_all(b"GET /api/server HTTP/1.1\r\nHost: 127.0.0.1\r\n").unwrap();

    // Slots are reserved in accept order before workers spawn, so the first
    // probe is normally shed. Poll for that event; two seconds is a failure
    // ceiling, not a mandatory wait. An admitted probe holds a slot only while
    // served, then releases it, so polling cannot starve itself.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    let (status3, headers3, body3) = loop {
        let response = http_request_with_headers(
            port,
            "GET /api/server HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n",
        );
        if response.0.contains("503") || std::time::Instant::now() >= deadline {
            break response;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    assert!(
        status3.contains("503"),
        "connection beyond cap should be shed with 503, got: {status3}\nbody: {body3}"
    );
    assert_eq!(
        headers3.get("retry-after").map(String::as_str),
        Some("1"),
        "shed 503 should carry Retry-After: 1, got headers: {headers3:?}"
    );
    assert!(
        body3.contains("service_unavailable") || body3.contains("retry_after"),
        "503 body should contain shed fields, got: {body3}"
    );

    // Drop conn1 and conn2 — closing the sockets causes read_request to return
    // None (EOF), the worker threads complete, and the OnDrop guards release
    // their slots.
    drop(conn1);
    drop(conn2);

    // Observe admission while the workers reach EOF and release their slots
    // via OnDrop. Shed probes reserve no slot: try_enqueue does not increment
    // on refusal. Two seconds is a failure ceiling, not a mandatory wait;
    // non-503 errors still fail below.
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    let status4 = loop {
        let (status, _) = get(port, "/api/server");
        if !status.contains("503") || std::time::Instant::now() >= deadline {
            break status;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    };
    assert!(
        status4.contains("200"),
        "post-release connection should succeed with 200, got: {status4}"
    );

    host.stop();
}
