// codechi:test rit
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

use aria_mcp::http_server::bind_loopback;
use aria_mcp::http_server::test_seams::{spawn_http_server, HttpGates};
use serving_lib::ConcurrencyGate;
use aria_mcp::server::ServerConfig;

#[test]
fn malformed_http_heads_are_silently_dropped() {
    let listener = bind_loopback(0).expect("bind loopback");
    let port = listener.local_addr().unwrap().port();
    let server = spawn_http_server(
        listener,
        4 * 1024 * 1024,
        ServerConfig::default_inmemory(),
        None,
        None,
        HttpGates {
            normal: ConcurrencyGate::new(4, 4),
            sse: ConcurrencyGate::new(2, 0),
        },
    ).expect("start HTTP server");
    let body = crate::ping::ping("1");
    let cases = [
        ("bare LF", "X-Test: one\ntwo\r\n", false, false),
        ("bare CR", "X-Test: one\rtwo\r\n", false, false),
        ("obs-fold", "X-Test: one\r\n two\r\n", false, false),
        ("empty name", ": value\r\n", false, false),
        ("SP before colon", "X-Test : value\r\n", false, false),
        ("HTAB before colon", "X-Test\t: value\r\n", false, false),
        ("non-token name", "X@A: value\r\n", false, false),
        ("well-formed control", "X-Test: value\r\n", true, false),
        ("differing Content-Length", "Content-Length: 999\r\ncontent-length: 40\r\n", false, true),
        ("differing Content-Length in another case", "Content-Length: 999\r\ncOnTeNt-LeNgTh: 40\r\n", false, true),
        ("fullwidth digit Content-Length", "Content-Length: \u{FF14}\u{FF10}\r\n", false, true),
        ("Arabic-Indic digit Content-Length", "Content-Length: \u{0664}\u{0660}\r\n", false, true),
        ("ideographic space Content-Length", "Content-Length: \u{3000}40\r\n", false, true),
        ("signed Content-Length", "Content-Length: +40\r\n", false, true),
        ("negative Content-Length", "Content-Length: -5\r\n", false, true),
        ("non-digit Content-Length", "Content-Length: abc\r\n", false, true),
        ("empty Content-Length", "Content-Length: \r\n", false, true),
        ("inner space Content-Length", "Content-Length: 4 0\r\n", false, true),
        ("list Content-Length", "Content-Length: 40, 40\r\n", false, true),
        ("nonbreaking space Content-Length", "Content-Length: \u{00a0}40\r\n", false, true),
        ("overflowing Content-Length", "Content-Length: 99999999999999999999\r\n", false, true),
        ("equal Content-Length repeated", "Content-Length: 40\r\ncontent-length: 040\r\n", true, true),
    ];
    let mut failures = Vec::new();
    for (name, extra_header, valid, has_content_length) in cases {
        let mut client = TcpStream::connect(("127.0.0.1", port)).expect("connect");
        client.set_read_timeout(Some(Duration::from_secs(15))).unwrap();
        let content_length = if has_content_length { String::new() } else { format!("Content-Length: {}\r\n", body.len()) };
        let request = format!(
            "POST / HTTP/1.1\r\nHost: 127.0.0.1\r\nContent-Type: application/json\r\n{content_length}{extra_header}\r\n{body}"
        );
        client.write_all(request.as_bytes()).expect("send request");
        let mut response = Vec::new();
        match client.read_to_end(&mut response) {
            Err(error) => failures.push(format!("{name}: read failed: {error}")),
            Ok(_) if valid && !response.starts_with(b"HTTP/1.1 200") => {
                failures.push(format!("{name}: expected HTTP 200, got {} bytes", response.len()));
            }
            Ok(_) if !valid && !response.is_empty() => {
                failures.push(format!("{name}: expected no response, got {} bytes", response.len()));
            }
            Ok(_) => {}
        }
    }
    server.stop().expect("stop HTTP server");
    assert!(failures.is_empty(), "HTTP head mismatches:\n{}", failures.join("\n"));
}
