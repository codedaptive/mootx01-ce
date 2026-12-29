//! Shared setup for the HTTP transport tests: the in-memory dispatcher, the
//! single-threaded POST and GET round-trips over a loopback socket, and the
//! byte-search helper that splits a response head from its body.

use std::io::{Read, Write};
use std::net::TcpStream;

use aria_mcp::dispatcher::Dispatcher;
use aria_mcp::http_server::{bind_loopback, serve_once};
use aria_mcp::server::ServerConfig;

pub(super) fn make_dispatcher() -> Dispatcher {
    let config = ServerConfig::default_inmemory();
    Dispatcher::new(config.registry, &config.server_name, &config.server_version, &config.build_serial, None)
}

/// One HTTP request/response round-trip against a freshly bound listener.
/// Returns `(status, body_bytes)`.
pub(super) fn round_trip(method: &str, body: &str) -> (u16, Vec<u8>) {
    round_trip_with_origin(&make_dispatcher(), method, body, None)
}

/// Round-trip with an optional `Origin` header (for the CSRF/DNS-rebinding guard).
pub(super) fn round_trip_with_origin(dispatcher: &Dispatcher, method: &str, body: &str, origin: Option<&str>) -> (u16, Vec<u8>) {
    let listener = bind_loopback(0).expect("bind loopback");
    let port = listener.local_addr().unwrap().port();

    // Connect first: the TCP handshake completes via the listen backlog before
    // accept(), so a single thread can connect, send, then serve, then read.
    let mut client = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    let origin_line = origin.map(|o| format!("Origin: {o}\r\n")).unwrap_or_default();
    let request = format!(
        "{method} / HTTP/1.1\r\nHost: 127.0.0.1\r\n{origin_line}Content-Type: application/json\r\nContent-Length: {}\r\n\r\n{}",
        body.len(),
        body
    );
    client.write_all(request.as_bytes()).unwrap();
    client.flush().unwrap();

    serve_once(&listener, &dispatcher, 4 * 1024 * 1024, None);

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
    (status, resp[sep + 4..].to_vec())
}

pub(super) fn find(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).position(|w| w == needle)
}

/// Round-trip a GET request to a specific path against a fresh empty
/// dispatcher. Returns `(status, body_bytes)`.
pub(super) fn round_trip_get(path: &str) -> (u16, Vec<u8>) {
    round_trip_get_with(path, make_dispatcher())
}

/// Round-trip a GET request to a specific path against a caller-supplied
/// dispatcher (so tests can seed the estate store before the request).
/// Returns `(status, body_bytes)`.
pub(super) fn round_trip_get_with(path: &str, dispatcher: Dispatcher) -> (u16, Vec<u8>) {
    round_trip_get_with_stats_store(path, dispatcher, None)
}

/// Round-trip a GET request with an optional stats store (for /api/graph snapshot
/// reads). Pass `Some(store)` to exercise the store-read path; `None` returns
/// `structurePending: true` (no snapshot available).
pub(super) fn round_trip_get_with_stats_store(
    path: &str,
    dispatcher: Dispatcher,
    stats_store: Option<&observer_sink::StatsStore>,
) -> (u16, Vec<u8>) {
    let listener = bind_loopback(0).expect("bind loopback");
    let port = listener.local_addr().unwrap().port();

    let mut client = TcpStream::connect(("127.0.0.1", port)).expect("connect");
    let request = format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Length: 0\r\n\r\n");
    client.write_all(request.as_bytes()).unwrap();
    client.flush().unwrap();

    serve_once(&listener, &dispatcher, 4 * 1024 * 1024, stats_store);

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
    (status, resp[sep + 4..].to_vec())
}
