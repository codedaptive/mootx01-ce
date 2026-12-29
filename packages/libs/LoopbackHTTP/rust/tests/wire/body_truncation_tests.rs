// codechi:test zit
use super::socket_pair::{send_and_shut, socket_pair};
use loopback_http::HTTPRequest;
use std::collections::HashMap;
use std::os::fd::AsRawFd;

fn read_with_body_cap(raw: &str, max_body_bytes: usize) -> Option<HTTPRequest> {
    let (a, b) = socket_pair();
    send_and_shut(&a, raw.as_bytes());
    HTTPRequest::read(b.as_raw_fd(), HTTPRequest::DEFAULT_MAX_HEADER_BYTES, max_body_bytes)
}

fn read_default(raw: &str) -> Option<HTTPRequest> {
    read_with_body_cap(raw, HTTPRequest::DEFAULT_MAX_BODY_BYTES)
}

#[test]
fn capped_body_is_truncated() {
    let req = read_with_body_cap("POST /cap HTTP/1.1\r\nContent-Length: 10\r\n\r\n0123456789", 4)
        .expect("a body cut short by the cap still returns a request");
    assert_eq!(req.body.len(), 4);
    assert_eq!(req.content_length, 10);
    assert!(req.is_body_truncated());
}

#[test]
fn full_body_is_not_truncated() {
    let req = read_default("POST /full HTTP/1.1\r\nContent-Length: 5\r\n\r\nhello").expect("request");
    assert_eq!(req.body, b"hello");
    assert_eq!(req.content_length, 5);
    assert!(!req.is_body_truncated());
}

#[test]
fn eof_short_body_is_truncated() {
    let req = read_default("POST /short HTTP/1.1\r\nContent-Length: 10\r\n\r\nabc")
        .expect("an EOF-short body still returns a request");
    assert_eq!(req.body, b"abc");
    assert_eq!(req.content_length, 10);
    assert!(req.is_body_truncated());
}

#[test]
fn get_without_content_length() {
    let req = read_default("GET /plain HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").expect("request");
    assert_eq!(req.content_length, 0);
    assert!(!req.is_body_truncated());
}

#[test]
fn invalid_content_length_is_refused() {
    let rows = ["Content-Length: -5", "Content-Length: abc", "Content-Length: 5\r\nContent-Length: 6"];
    for headers in rows {
        let raw = format!("POST /bad-length HTTP/1.1\r\n{headers}\r\n\r\nhello!");
        assert_eq!(read_default(&raw), None, "{headers:?}");
    }
}

#[test]
fn zero_content_length_parameter_is_stored() {
    let req = HTTPRequest::new("GET".into(), "/".into(), String::new(), HashMap::new(), Vec::new(), 0);
    assert_eq!(req.content_length, 0);
    assert!(!req.is_body_truncated());
}

#[test]
fn content_length_parameter_is_stored() {
    let req = HTTPRequest::new("POST".into(), "/manual".into(), String::new(), HashMap::new(), Vec::new(), 10);
    assert_eq!(req.content_length, 10);
    assert!(req.is_body_truncated());
}
