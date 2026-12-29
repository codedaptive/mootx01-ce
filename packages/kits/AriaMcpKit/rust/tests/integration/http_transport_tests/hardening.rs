//! Hardening: the RPC counter, the 503 shed response, and a slow client that
//! does not block a fast concurrent request.

use std::io::{Read, Write};

use aria_mcp::http_server::{
    bind_loopback, GLOBAL_RPC_COUNTER,
    test_seams::{serve_http, HttpGates},
};
use aria_mcp::server::ServerConfig;
use serving_lib::ConcurrencyGate;

use super::support::round_trip;

// ─────────────────────────────────────────────────────────────────────────────
// MARK: - Hardening tests (backpressure + counters)
// ─────────────────────────────────────────────────────────────────────────────

/// GLOBAL_RPC_COUNTER increments for every non-202 response.
#[test]
fn rpc_counter_increments_on_round_trip() {
    let before = GLOBAL_RPC_COUNTER.load(std::sync::atomic::Ordering::Relaxed);
    // A successful initialize round-trip produces HTTP 200 → RPC counter +1.
    round_trip(
        "POST",
        r#"{"jsonrpc":"2.0","id":99,"method":"initialize","params":{"protocolVersion":"2024-11-05"}}"#,
    );
    let after = GLOBAL_RPC_COUNTER.load(std::sync::atomic::Ordering::Relaxed);
    assert!(after > before, "RPC counter must increment after a dispatched call");
}

// ─────────────────────────────────────────────────────────────────────────────
// MARK: - slow client does not block fast concurrent request
// ─────────────────────────────────────────────────────────────────────────────

/// Wait for an observable admission/release event, not a scheduler-sized delay.
/// The deadline bounds a broken test; it is not a request-latency assertion.
/// The server-owned gate exposes only a depth snapshot, not a change notification,
/// so socket admission/release has no event this client can wait on directly.
fn wait_for_normal_gate_depth(gate: &ConcurrencyGate, expected: usize) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(15);
    while gate.current_depth() != expected {
        assert!(std::time::Instant::now() < deadline,
            "normal gate must reach depth {expected}; got {}", gate.current_depth());
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
}

/// A fast request completes while the first client's body is still withheld.
/// Both use the real server and a two-slot gate. Only after observing the fast
/// response and the slow client's outstanding admission do we send the slow body.
#[test]
fn slow_client_does_not_block_fast_concurrent_request() {
    use std::net::TcpStream;
    use std::sync::Arc;
    use std::time::Duration;

    let config = ServerConfig::default_inmemory();
    let listener = bind_loopback(0).expect("bind loopback");
    let port = listener.local_addr().unwrap().port();
    // Explicit local gates avoid process-global environment reads and let this
    // test observe its own connections, independently of the shared harness.
    let gates = HttpGates {
        normal: ConcurrencyGate::new(2, 0),
        sse: ConcurrencyGate::new(16, 0),
    };
    let gate = Arc::clone(&gates.normal);
    let server_thread = std::thread::spawn(move || {
        serve_http(listener, 4 * 1024 * 1024, config, None, Some(2), gates)
            .expect("serve_http must not fail during test");
    });

    let mut slow = TcpStream::connect(("127.0.0.1", port)).expect("slow connect");
    let slow_body = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#;
    let slow_head = format!(
        "POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
        slow_body.len()
    );
    slow.write_all(slow_head.as_bytes()).unwrap();
    slow.flush().unwrap();
    wait_for_normal_gate_depth(&gate, 1);

    let mut fast = TcpStream::connect(("127.0.0.1", port)).expect("fast connect");
    let fast_body = r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#;
    let fast_req = format!(
        "POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        fast_body.len(), fast_body
    );
    fast.write_all(fast_req.as_bytes()).unwrap();
    fast.flush().unwrap();
    // A generous liveness deadline fails a blocked request without grading host
    // speed. The ordering proof is that the slow body has not been sent at all.
    fast.set_read_timeout(Some(Duration::from_secs(15))).unwrap();
    let mut fast_resp = Vec::new();
    fast.read_to_end(&mut fast_resp).expect("fast response must complete while the slow body is withheld");
    let fast_text = String::from_utf8_lossy(&fast_resp);
    assert!(
        fast_text.contains("200") || fast_text.contains("tools"),
        "fast response must be HTTP 200 or contain tools: {:?}",
        &fast_text[..fast_text.len().min(200)]
    );
    wait_for_normal_gate_depth(&gate, 1);
    // A disconnected or timed-out slow peer must not masquerade as a held slot.
    slow.set_nonblocking(true).unwrap();
    assert_eq!(slow.peek(&mut [0_u8; 1]).unwrap_err().kind(), std::io::ErrorKind::WouldBlock,
        "slow client must still be connected and awaiting its withheld body");
    slow.set_nonblocking(false).unwrap();
    assert_eq!(gate.current_depth(), 1, "slow client still holds its admission after the fast response");

    slow.write_all(slow_body.as_bytes()).unwrap();
    slow.flush().unwrap();
    slow.set_read_timeout(Some(Duration::from_secs(15))).unwrap();
    let mut slow_resp = Vec::new();
    slow.read_to_end(&mut slow_resp).expect("slow response after body release");
    let slow_text = String::from_utf8_lossy(&slow_resp);
    assert!(slow_text.contains("200") || slow_text.contains("tools"), "slow request must drain: {slow_text}");
    server_thread.join().expect("server thread must not panic");
    wait_for_normal_gate_depth(&gate, 0);
}
