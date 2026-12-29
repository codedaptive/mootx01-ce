//! A non-UTF-8 request head gets no response, and the listener then serves the next request (K-620).

use super::support::{exchange, loopback_host, raw_exchange, request, started_host, Ending, STATUS_200};

// ───────────── non-UTF-8 request head: no response, then the listener serves ─────────

/// K-620 (Swift `HTTPRequest`/`HTTPReadAPI` parity): a request whose head is not valid UTF-8
/// gets no response bytes. The connection must end (EOF or reset) after the request was
/// written; a timeout fails the vector. The same head with ASCII `x` instead of FF must
/// get a response, matching the Swift shape control. The listener must then still serve
/// the next valid request, so a drop does not take the accept loop down with it.
fn assert_non_utf8_head_gets_no_response(port: u16, raw: &[u8], what: &str) {
    assert_eq!(raw.iter().filter(|&&byte| byte == 0xFF).count(), 1, "each vector changes exactly one byte");
    let ascii: Vec<u8> = raw.iter().map(|&byte| if byte == 0xFF { b'x' } else { byte }).collect();
    let before = raw_exchange(port, &ascii);
    assert!(
        before.bytes.starts_with(b"HTTP/1.1 "),
        "{what}: the same-shape ASCII head must get an HTTP response"
    );
    assert!(
        matches!(before.ending, Ending::Eof | Ending::Reset),
        "{what}: the ASCII control must end, not time out: {:?}", before.ending
    );

    let observed = raw_exchange(port, raw);
    assert!(
        !matches!(observed.ending, Ending::Timeout | Ending::Other(_)),
        "{what}: the server must end the connection, not hang or fail: {:?}",
        observed.ending
    );
    assert!(
        observed.bytes.is_empty(),
        "{what}: a non-UTF-8 request head must get no response, got {} bytes: {:?}",
        observed.bytes.len(),
        String::from_utf8_lossy(&observed.bytes)
    );
    let host_hdr = loopback_host(port);
    let next = request("GET", "/api/server", &[("Host", host_hdr.as_str())], b"");
    let reply = exchange(port, &next);
    assert_eq!(reply.status_line, STATUS_200, "{what}: the next valid request must be served");
}

/// K-620: a request line with a non-UTF-8 byte (`GET /api/` FF ` HTTP/1.1`) gets no response.
/// A lossy decode turns the byte into U+FFFD and answers the unknown path with 404.
#[test]
fn non_utf8_request_head_gets_no_response_in_the_request_line() {
    let host = started_host();
    let port = host.bound_http_port();
    let mut raw = b"GET /api/\xFF HTTP/1.1\r\n".to_vec();
    raw.extend_from_slice(
        format!("Host: {}\r\nConnection: close\r\n\r\n", loopback_host(port)).as_bytes(),
    );
    assert_non_utf8_head_gets_no_response(port, &raw, "request line");
}

/// K-620: the strictness covers the whole head, not only the request line. The invalid byte
/// sits in a header the server never reads, so only a head-wide strict decode refuses it; a
/// lossy decode serves `/api/server` with 200.
#[test]
fn non_utf8_request_head_gets_no_response_in_a_header_value() {
    let host = started_host();
    let port = host.bound_http_port();
    let mut raw = b"GET /api/server HTTP/1.1\r\n".to_vec();
    raw.extend_from_slice(format!("Host: {}\r\nX-Probe: a", loopback_host(port)).as_bytes());
    raw.push(0xFF);
    raw.extend_from_slice(b"b\r\nConnection: close\r\n\r\n");
    assert_non_utf8_head_gets_no_response(port, &raw, "header value");
}
