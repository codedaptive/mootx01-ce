use std::io::{Read, Write};
use std::net::TcpStream;
use std::sync::atomic::Ordering;

use aria_mcp::http_server::{
    bind_loopback, serve_once, GLOBAL_4XX_COUNTER, GLOBAL_RPC_COUNTER,
    test_seams::{serve_http, HttpGates},
};
use aria_mcp::server::ServerConfig;
use serving_lib::ConcurrencyGate;

use super::support::{find, make_dispatcher, round_trip_get};

#[test]
fn http_foreign_host_is_refused_before_the_body() {
    let mut rows = Vec::new();
    for (method, path, accept) in [
        ("GET", "/api/graph", ""),
        ("POST", "/mcp", ""),
        ("PUT", "/mcp", ""),
        ("DELETE", "/mcp", ""),
        ("OPTIONS", "/mcp", ""),
        ("GET", "/api/events", "Accept: text/event-stream\r\n"),
    ] {
        for host in ["evil.example", "[::1]evil", "localhost:000001", "localhost:abc"] {
            rows.push((method, path, host, std::thread::spawn(move || {
                let listener = bind_loopback(0).unwrap();
                let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
                client.set_read_timeout(Some(std::time::Duration::from_secs(10))).unwrap();
                let request = format!("{method} {path} HTTP/1.1\r\nHost: {host}\r\n{accept}Content-Length: 1048576\r\n\r\n");
                client.write_all(request.as_bytes()).unwrap();
                let gates = HttpGates { normal: ConcurrencyGate::new(4, 4), sse: ConcurrencyGate::new(2, 0) };
                let server = std::thread::spawn(move || {
                    serve_http(listener, 4 * 1024 * 1024, ServerConfig::default_inmemory(), None, Some(1), gates).unwrap();
                });
                let mut response = Vec::new();
                let result = client.read_to_end(&mut response);
                drop(client);
                server.join().unwrap();
                let separator = find(&response, b"\r\n\r\n");
                let valid = separator.is_some_and(|index| {
                    response[..index].split(|byte| *byte == b'\n').next() == Some(b"HTTP/1.1 421 Misdirected Request\r".as_slice())
                        && &response[index + 4..] == br#"{"error":"misdirected_request"}"#
                });
                if result.is_ok() && valid {
                    None
                } else {
                    Some(format!("read {result:?}, response {:?}", String::from_utf8_lossy(&response)))
                }
            })));
        }
    }
    let mut failures = Vec::new();
    for (method, path, host, row) in rows {
        match row.join() {
            Ok(None) => (),
            Ok(Some(failure)) => failures.push(format!("{method} {path}, Host {host}: {failure}")),
            Err(_) => failures.push(format!("{method} {path}, Host {host}: row panicked")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn http_foreign_host_refusal_survives_unread_body() {
    let listener = bind_loopback(0).unwrap();
    let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    client.set_read_timeout(Some(std::time::Duration::from_secs(10))).unwrap();
    client.write_all(b"POST /mcp HTTP/1.1\r\nHost: evil.example\r\nContent-Length: 1048576\r\n\r\n").unwrap();
    client.write_all(&[b'x'; 65536]).unwrap();
    let gates = HttpGates { normal: ConcurrencyGate::new(4, 4), sse: ConcurrencyGate::new(2, 0) };
    let server = std::thread::spawn(move || {
        serve_http(listener, 4 * 1024 * 1024, ServerConfig::default_inmemory(), None, Some(1), gates).unwrap();
    });
    let mut response = Vec::new();
    let result = client.read_to_end(&mut response);
    drop(client);
    server.join().unwrap();
    assert!(result.is_ok(), "response read failed: {result:?}");
    let separator = find(&response, b"\r\n\r\n").unwrap();
    assert_eq!(String::from_utf8_lossy(&response[..separator]).lines().next(), Some("HTTP/1.1 421 Misdirected Request"));
    assert_eq!(&response[separator + 4..], br#"{"error":"misdirected_request"}"#);
}

#[test]
fn http_trailing_cr_host_is_closed_without_reply() {
    let listener = bind_loopback(0).unwrap();
    let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    client.set_read_timeout(Some(std::time::Duration::from_secs(10))).unwrap();
    client.write_all(b"GET /api/graph HTTP/1.1\r\nHost: localhost\r\r\nContent-Length: 0\r\n\r\n").unwrap();
    let gates = HttpGates { normal: ConcurrencyGate::new(4, 4), sse: ConcurrencyGate::new(2, 0) };
    let server = std::thread::spawn(move || {
        serve_http(listener, 4 * 1024 * 1024, ServerConfig::default_inmemory(), None, Some(1), gates).unwrap();
    });
    let mut response = Vec::new();
    let result = client.read_to_end(&mut response);
    drop(client);
    server.join().unwrap();
    assert!(result.is_ok(), "response read failed: {result:?}");
    assert_eq!(response, b"");
}

#[test]
fn http_bad_host_wins_over_bad_origin() {
    let mut failures = Vec::new();
    for (method, path) in [("GET", "/api/graph"), ("POST", "/mcp"), ("GET", "/api/events")] {
        let listener = bind_loopback(0).unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let body = if method == "POST" { r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"# } else { "" };
        let request = format!("{method} {path} HTTP/1.1\r\nHost: evil.example\r\nOrigin: http://evil.example\r\nAccept: text/event-stream\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", body.len());
        client.write_all(request.as_bytes()).unwrap();
        let gates = HttpGates { normal: ConcurrencyGate::new(4, 4), sse: ConcurrencyGate::new(2, 0) };
        let handle = std::thread::spawn(move || {
            serve_http(listener, 4 * 1024 * 1024, ServerConfig::default_inmemory(), None, Some(1), gates).unwrap();
        });
        let mut response = Vec::new();
        client.read_to_end(&mut response).unwrap();
        handle.join().unwrap();
        let text = String::from_utf8_lossy(&response);
        if !text.starts_with("HTTP/1.1 421 ") {
            failures.push(format!("{method} {path}: {}", text.lines().next().unwrap_or("")));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn serve_once_non_loopback_host_counts_non_sse_only() {
    if crate::reexec::run_in_child() { return; }
    let body = r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#;
    let cases = [
        ("non-SSE POST", format!("POST /mcp HTTP/1.1\r\nHost: evil.example\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}", body.len()), 1),
        ("SSE GET", "GET /api/events HTTP/1.1\r\nHost: evil.example\r\nAccept: text/event-stream\r\nContent-Length: 0\r\n\r\n".to_owned(), 0),
    ];
    let mut failures = Vec::new();
    for (name, request, expected_delta) in cases {
        let listener = bind_loopback(0).unwrap();
        let mut client = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        client.set_read_timeout(Some(std::time::Duration::from_secs(30))).unwrap();
        client.write_all(request.as_bytes()).unwrap();
        let before_4xx = GLOBAL_4XX_COUNTER.load(Ordering::Relaxed);
        let before_rpc = GLOBAL_RPC_COUNTER.load(Ordering::Relaxed);
        serve_once(&listener, &make_dispatcher(), 4 * 1024 * 1024, None);
        let mut response = Vec::new();
        client.read_to_end(&mut response).unwrap();
        let delta_4xx = GLOBAL_4XX_COUNTER.load(Ordering::Relaxed) - before_4xx;
        let delta_rpc = GLOBAL_RPC_COUNTER.load(Ordering::Relaxed) - before_rpc;
        if !response.starts_with(b"HTTP/1.1 421 ") || delta_4xx != expected_delta || delta_rpc != expected_delta {
            failures.push(format!("{name}: response {:?}, 4xx delta {delta_4xx}, rpc delta {delta_rpc}; expected 421 and deltas {expected_delta}", String::from_utf8_lossy(&response)));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

/// A GET with a loopback Host header must succeed (200), not be blocked.
#[test]
fn http_get_with_loopback_host_succeeds() {
    let (status, _) = round_trip_get("/api/graph");
    assert_eq!(status, 200);
}

/// A GET with absent Host must succeed (curl omits Host).
#[test]
fn http_get_with_absent_host_succeeds() {
    let listener = bind_loopback(0).expect("bind");
    let port = listener.local_addr().unwrap().port();
    let dispatcher = make_dispatcher();

    let mut client = TcpStream::connect(format!("127.0.0.1:{port}")).expect("connect");
    // No Host header — absent host must be allowed.
    let req = "GET /api/graph HTTP/1.1\r\nContent-Length: 0\r\n\r\n".to_string();
    client.write_all(req.as_bytes()).unwrap();
    client.flush().unwrap();

    serve_once(&listener, &dispatcher, 4 * 1024 * 1024, None);

    let mut resp = Vec::new();
    client.read_to_end(&mut resp).unwrap();
    let status: u16 = String::from_utf8_lossy(&resp)
        .lines()
        .next()
        .unwrap_or("")
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse().ok())
        .unwrap_or(0);
    assert_eq!(status, 200, "absent Host must be allowed; got {status}");
}
