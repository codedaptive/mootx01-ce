//! The SSE event stream: the response head and a live heartbeat, the plain GET
//! fallback without the Accept header, and SSE streams kept off the normal gate.

use aria_mcp::http_server::{
    bind_loopback, serve_once,
    test_seams::{serve_http, HttpGates},
};
use aria_mcp::server::ServerConfig;
use serving_lib::ConcurrencyGate;

use super::support::{find, make_dispatcher};

// ─────────────────────────────────────────────────────────────────────────────
// MARK: - SSE event-stream tests
// ─────────────────────────────────────────────────────────────────────────────

/// GET /api/events WITHOUT Accept: text/event-stream falls through to the
/// normal GET router and returns 404.
#[test]
fn sse_get_without_accept_header_returns_404() {
    let listener = bind_loopback(0).expect("bind loopback");
    let port = listener.local_addr().unwrap().port();
    let dispatcher = make_dispatcher();

    let mut client = std::net::TcpStream::connect(("127.0.0.1", port)).expect("connect");
    // No Accept: text/event-stream — the SSE branch must not fire.
    let request = format!(
        "GET /api/events HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 0\r\n\r\n"
    );
    use std::io::Write;
    client.write_all(request.as_bytes()).unwrap();
    client.flush().unwrap();

    serve_once(&listener, &dispatcher, 4 * 1024 * 1024, None);

    use std::io::Read;
    let mut resp = Vec::new();
    client.read_to_end(&mut resp).unwrap();

    let sep = find(&resp, b"\r\n\r\n").expect("response has header terminator");
    let head = String::from_utf8_lossy(&resp[..sep]).to_string();
    let status: u16 = head
        .lines()
        .next()
        .unwrap()
        .split(' ')
        .nth(1)
        .unwrap()
        .parse()
        .unwrap();

    assert_eq!(status, 404, "GET /api/events without Accept: text/event-stream must return 404");
}

// ─────────────────────────────────────────────────────────────────────────────
// MARK: - SSE gate isolation
// ─────────────────────────────────────────────────────────────────────────────

/// Verifies that concurrent SSE connections do NOT consume slots from the normal
/// request/response gate. The test opens N SSE connections that hold
/// their sockets open, then verifies a normal POST completes without waiting for
/// the SSE connections to close.
///
/// Setup: normal gate maxConcurrent=1 (tight — any slot leak is fatal);
/// SSE gate maxConcurrent=4 (room for the test SSE clients).
/// If SSE were consuming normal gate slots, the POST would block waiting for one
/// of the SSE clients to disconnect and release its slot.
#[test]
fn sse_streams_do_not_starve_normal_gate_slots() {
    use std::io::{Read, Write};
    use std::net::TcpStream;

    let config = ServerConfig::default_inmemory();
    let listener = bind_loopback(0).expect("bind loopback");
    let port = listener.local_addr().unwrap().port();

    // Tight normal gate: 1 concurrent slot.
    // If SSE consumed this slot, the POST below would block until an SSE client disconnects.
    // Generous SSE gate: 4 concurrent SSE streams — room for our 3 test clients.
    // Exact capacities are needed; http_gates_from_env() would race on env vars.
    let gates = HttpGates {
        normal: ConcurrencyGate::new(1, 4),
        sse: ConcurrencyGate::new(4, 0),
    };

    // Serve 4 connections: 3 SSE + 1 POST.
    let server_thread = std::thread::spawn(move || {
        serve_http(listener, 4 * 1024 * 1024, config, None, Some(4), gates)
            .expect("serve_http must not fail during test");
    });

    // The listener is already bound; connecting needs no server-start delay.
    // Connect 3 SSE clients and leave them open.
    let mut sse_clients: Vec<TcpStream> = Vec::new();
    for _ in 0..3 {
        let mut client = TcpStream::connect(format!("127.0.0.1:{port}")).expect("connect SSE");
        client.set_read_timeout(Some(std::time::Duration::from_secs(15))).unwrap();
        let req = "GET /api/events HTTP/1.1\r\nHost: 127.0.0.1\r\nAccept: text/event-stream\r\nOrigin: http://127.0.0.1\r\n\r\n";
        client.write_all(req.as_bytes()).unwrap();
        client.flush().unwrap();
        // A complete response head is the stream-established event. Stop at its
        // terminator, not at a timeout waiting for the 15-second heartbeat.
        let mut head = Vec::new();
        while !head.ends_with(b"\r\n\r\n") {
            let mut byte = [0];
            client.read_exact(&mut byte).expect("SSE response head must arrive");
            head.push(byte[0]);
        }
        assert!(head.starts_with(b"HTTP/1.1 200"), "SSE must be accepted: {head:?}");
        sse_clients.push(client);
    }

    // Now issue a normal POST while all 3 SSE connections are still open.
    // SSE holds the test_sse_gate and the normal_gate slot is free. If SSE
    // shared the normal gate, the first SSE client would hold it and this POST
    // would stall until a timeout or disconnect.
    let frame = r#"{"jsonrpc":"2.0","id":99,"method":"ping"}"#;
    let frame_bytes = frame.as_bytes();
    let http_req = format!(
        "POST /mcp/v1/message HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\nContent-Length: {}\r\nOrigin: http://127.0.0.1\r\n\r\n{}",
        frame_bytes.len(),
        frame
    );
    let mut post_client = TcpStream::connect(format!("127.0.0.1:{port}")).expect("connect POST");
    // POST must complete within 3 seconds. If the gate is starved this will time out.
    post_client.set_read_timeout(Some(std::time::Duration::from_secs(3))).ok();
    post_client.write_all(http_req.as_bytes()).unwrap();
    post_client.flush().unwrap();

    let mut resp = Vec::new();
    let mut buf = [0u8; 4096];
    loop {
        match post_client.read(&mut buf) {
            Ok(0) | Err(_) => break,
            Ok(n) => { resp.extend_from_slice(&buf[..n]); }
        }
    }

    // Close SSE clients to let the server thread exit cleanly.
    drop(sse_clients);
    let _ = server_thread.join();

    let resp_text = String::from_utf8_lossy(&resp);
    let first_line = resp_text.lines().next().unwrap_or("");
    let parts: Vec<&str> = first_line.split_whitespace().collect();
    let status: u16 = parts.get(1).and_then(|s| s.parse().ok()).unwrap_or(0);
    assert_eq!(
        status, 200,
        "POST must complete with 200 while SSE streams are open; got {status}. Response: {}",
        &resp_text[..resp_text.len().min(300)]
    );
    assert!(
        resp_text.contains("\"result\""),
        "POST response must contain JSON-RPC result; got: {}",
        &resp_text[..resp_text.len().min(300)]
    );
}
