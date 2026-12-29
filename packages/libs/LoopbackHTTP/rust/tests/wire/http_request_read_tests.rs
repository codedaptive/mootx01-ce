// codechi:test zit
use super::socket_pair::socket_pair;
use loopback_http::{HTTPRequest, POSIXSocket};
use std::os::fd::AsRawFd;

#[test]
fn parse_get() {
    let (a, b) = socket_pair();
    let raw = "GET /api/events?stream=1 HTTP/1.1\r\n\
        Host: 127.0.0.1\r\n\
        Accept: text/event-stream\r\n\
        Origin: http://localhost:7077\r\n\
        Authorization: Bearer abc123\r\n\r\n";
    POSIXSocket::send_all(a.as_raw_fd(), raw.as_bytes());
    drop(a);

    let req = HTTPRequest::read(b.as_raw_fd(), HTTPRequest::DEFAULT_MAX_HEADER_BYTES, HTTPRequest::DEFAULT_MAX_BODY_BYTES)
        .expect("request");
    assert_eq!(req.method, "GET");
    assert_eq!(req.path, "/api/events");
    assert_eq!(req.query, "stream=1");
    assert!(req.wants_event_stream());
    assert_eq!(req.origin(), Some("http://localhost:7077"));
    assert_eq!(req.bearer_token().as_deref(), Some("abc123"));
}

#[test]
fn parse_post_body() {
    let (a, b) = socket_pair();
    let raw = "POST /api/control/retention HTTP/1.1\r\nContent-Length: 16\r\n\r\n{\"seconds\":3600}";
    POSIXSocket::send_all(a.as_raw_fd(), raw.as_bytes());
    drop(a);

    let req = HTTPRequest::read(b.as_raw_fd(), HTTPRequest::DEFAULT_MAX_HEADER_BYTES, HTTPRequest::DEFAULT_MAX_BODY_BYTES)
        .expect("request");
    assert_eq!(req.method, "POST");
    assert_eq!(req.path, "/api/control/retention");
    assert_eq!(req.body, b"{\"seconds\":3600}");
}
