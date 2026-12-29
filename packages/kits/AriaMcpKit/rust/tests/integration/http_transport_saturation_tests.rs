// codechi:test rit
//! End-to-end HTTP saturation proof: an integration test (rule 11, S-473). It runs
//! the real `serve_http` server on a real loopback TCP socket with a one-running,
//! one-queued normal gate, holds two admitted clients' bodies, and checks that a
//! third connection reads 503, Retry-After and `service_unavailable` on the wire
//! while both admissions are held, then that both admitted clients drain with a
//! reply and the gate returns to depth 0. It asserts no time bound: S-473 item 1
//! dropped the 400 ms bound the first wire proof carried, because a
//! 503 read at all, with both bodies still held, proves the reply came while both
//! admissions were live (rule 11: a test proves an outcome, not a speed). Its read
//! timeouts and the gate-depth wait's deadline only stop a broken test.
//!
//! Twin of Swift Tests/Integration/AriaMCPIntegrationTests/HTTPTransportSaturationTests.swift.

use std::io::{Read, Write};

use aria_mcp::http_server::{bind_loopback, test_seams::{serve_http, HttpGates}};
use serving_lib::ConcurrencyGate;
use aria_mcp::server::ServerConfig;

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

// ─────────────────────────────────────────────────────────────────────────────
// MARK: - end-to-end saturation proof: +1 reads 503 ON THE WIRE
// ─────────────────────────────────────────────────────────────────────────────

/// The overflow connection reads 503 + Retry-After + service_unavailable on
/// the wire while both admitted clients' bodies are still withheld. Gate depth
/// events establish capacity (one running slot plus one queue slot), not sleeps.
/// Neither admitted client can finish until after the overflow reply is checked.
///
/// Both bodies are held because admission order does not guarantee worker-start
/// order: B must not complete before A's worker starts on a contended host. Either
/// worker may hold the one running slot; the other waits. Releasing both bodies
/// after the 503 must drain both clients successfully and return depth to zero.
#[test]
fn saturation_overflow_reads_503_on_wire_while_slot_holder_in_flight() {
    use std::net::TcpStream;
    use std::sync::Arc;
    use std::time::Duration;

    // ── Server setup ─────────────────────────────────────────────────────────
    // gate: 1 concurrency slot + 1 soft-queue slot = total capacity 2.
    // connection_count=3: A (served as worker), B (served as worker), C (shed).
    // Exact capacities are needed; http_gates_from_env() would race on env vars.
    let gates = HttpGates {
        normal: ConcurrencyGate::new(1, 1),
        sse: ConcurrencyGate::new(16, 0),
    };
    // Clone the normal gate handle before it moves into HttpGates for the server,
    // so the assertions on current_depth() remain wired to the server's gate.
    let gate = Arc::clone(&gates.normal);

    let config = ServerConfig::default_inmemory();
    let listener = bind_loopback(0).expect("bind loopback");
    let port = listener.local_addr().unwrap().port();

    let server_thread = std::thread::spawn(move || {
        serve_http(listener, 4 * 1024 * 1024, config, None, Some(3), gates)
            .expect("serve_http must not fail during test");
    });

    // ── Connection A (body withheld) ─────────────────────────────────────────
    let mut a_conn = TcpStream::connect(("127.0.0.1", port)).expect("A connect");
    let slow_body = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#;

    // Send A's headers immediately (declares Content-Length so the server's
    // read_request blocks waiting for the body bytes).
    let a_head = format!(
        "POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
        slow_body.len()
    );
    a_conn.write_all(a_head.as_bytes()).expect("A headers");
    a_conn.flush().expect("A flush headers");

    wait_for_normal_gate_depth(&gate, 1);

    // ── Connection B (second admission, body also withheld) ────────────────────
    // Keep B incomplete too: even if its worker starts first, neither admission
    // can disappear while we wait for the two-slot capacity event.
    let b_body = r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#;
    let b_head = format!(
        "POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n",
        b_body.len()
    );
    let mut b_conn = TcpStream::connect(("127.0.0.1", port)).expect("B connect");
    b_conn.write_all(b_head.as_bytes()).expect("B headers");
    b_conn.flush().expect("B flush headers");
    wait_for_normal_gate_depth(&gate, 2);

    assert_eq!(
        gate.current_depth(),
        2,
        "gate depth must be 2 (one in-flight, one queued) before C connects"
    );

    // ── Connection C (+1 overflow) ────────────────────────────────────────────
    // C connects NOW. try_enqueue on the accept thread sees depth=2 ≥ 1+1=2
    // C must receive its reply before this thread sends either held body.
    let mut c_conn = TcpStream::connect(("127.0.0.1", port)).expect("C connect");
    c_conn.set_read_timeout(Some(Duration::from_secs(15))).unwrap();
    let mut c_resp = Vec::new();
    c_conn.read_to_end(&mut c_resp).expect("overflow reply must complete while both bodies are withheld");

    // Wire assertions: 503 and Retry-After must appear in C's raw response bytes.
    let c_text = String::from_utf8_lossy(&c_resp);
    assert!(
        c_text.contains("503"),
        "overflow (+1) connection must read 503 from the wire; got: {:?}",
        &c_text[..c_text.len().min(300)]
    );
    assert!(
        c_text.contains("Retry-After"),
        "overflow (+1) connection must read Retry-After from the wire; got: {:?}",
        &c_text[..c_text.len().min(300)]
    );
    assert!(
        c_text.contains("service_unavailable"),
        "overflow (+1) connection must read service_unavailable body from the wire; got: {:?}",
        &c_text[..c_text.len().min(300)]
    );

    // Ordering proof: neither body has been sent, both admissions remain, and
    // neither peer has received a response or been disconnected by a timeout.
    assert_eq!(gate.current_depth(), 2, "overflow reply arrived while both admissions are held");
    for conn in [&a_conn, &b_conn] {
        conn.set_nonblocking(true).unwrap();
        assert_eq!(conn.peek(&mut [0_u8; 1]).unwrap_err().kind(), std::io::ErrorKind::WouldBlock,
            "admitted client must still be awaiting its withheld body");
        conn.set_nonblocking(false).unwrap();
    }

    // ── Drain verification ────────────────────────────────────────────────────
    // Both bodies are released only after the wire refusal and held-slot proof.
    // No FIFO worker-start assumption is needed to drain the running and queued requests.
    a_conn.write_all(slow_body.as_bytes()).expect("A body");
    a_conn.flush().expect("A flush body");
    b_conn.write_all(b_body.as_bytes()).expect("B body");
    b_conn.flush().expect("B flush body");
    server_thread.join().expect("server thread must not panic");

    a_conn.set_read_timeout(Some(Duration::from_secs(15))).unwrap();
    let mut a_resp = Vec::new();
    a_conn.read_to_end(&mut a_resp).expect("A response after body release");
    let a_text = String::from_utf8_lossy(&a_resp);
    assert!(
        a_text.contains("200") || a_text.contains("tools"),
        "A (admitted) must complete successfully after body release; got: {:?}",
        &a_text[..a_text.len().min(300)]
    );

    b_conn.set_read_timeout(Some(Duration::from_secs(15))).unwrap();
    let mut b_resp = Vec::new();
    b_conn.read_to_end(&mut b_resp).expect("B response after body release");
    let b_text = String::from_utf8_lossy(&b_resp);
    assert!(
        b_text.contains("200") || b_text.contains("tools"),
        "B (admitted) must drain and complete successfully after body release; got: {:?}",
        &b_text[..b_text.len().min(300)]
    );

    // The peer can see EOF just before the worker drops its gate guard.
    wait_for_normal_gate_depth(&gate, 0);
    assert_eq!(gate.current_depth(), 0, "gate depth must be 0 after all connections complete");
}
