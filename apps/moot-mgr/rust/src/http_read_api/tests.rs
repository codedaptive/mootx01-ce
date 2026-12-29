// codechi:test zit
//! `HttpRequest::is_body_truncated` and `request_gate` unit tests.

use super::http_request::HttpRequest;
use super::request_gate::request_gate;

// ── HttpRequest::is_body_truncated and request_gate ───────────────────────

/// A request with the given Host, Origin, declared Content-Length and body bytes as
/// they were read off the wire.
fn request(host: Option<&str>, origin: Option<&str>, declared: usize, body: &[u8]) -> HttpRequest {
    HttpRequest {
        method: "POST".to_string(),
        path: "/api/control/monitoring/on".to_string(),
        query: String::new(),
        bearer_token: None,
        accept: None,
        origin: origin.map(str::to_string),
        host: host.map(str::to_string),
        content_length: declared,
        body: body.to_vec(),
    }
}

/// The status the gate refuses with, or `None` when the request may be routed.
fn gate_status(request: &HttpRequest) -> Option<u16> {
    request_gate(request).map(|(status, _, _)| status)
}

#[test]
fn body_is_truncated_only_when_read_falls_short_of_declared() {
    assert!(!request(None, None, 0, b"").is_body_truncated());
    assert!(!request(None, None, 4, b"{\"se").is_body_truncated());
    assert!(request(None, None, 10, b"{\"se").is_body_truncated());
    // Over the cap: the read stops at 64 KiB, so the body is shorter than declared.
    let capped = vec![b' '; 64 * 1024];
    assert!(request(None, None, 70_000, &capped).is_body_truncated());
}

#[test]
fn request_gate_checks_host_then_origin_then_body() {
    let loopback = Some("127.0.0.1:8080");
    let evil = Some("http://evil.example.com");
    // A clean request passes, and so does an absent Host and Origin.
    assert_eq!(gate_status(&request(loopback, None, 0, b"")), None);
    assert_eq!(gate_status(&request(None, None, 0, b"")), None);
    // A truncated body alone is 413.
    assert_eq!(gate_status(&request(loopback, None, 10, b"{\"se")), Some(413));
    // A foreign Origin outranks a truncated body.
    assert_eq!(gate_status(&request(loopback, evil, 10, b"{\"se")), Some(403));
    // A foreign Host outranks a foreign Origin and a truncated body.
    assert_eq!(gate_status(&request(Some("evil.example.com"), evil, 10, b"{\"se")), Some(421));
}
