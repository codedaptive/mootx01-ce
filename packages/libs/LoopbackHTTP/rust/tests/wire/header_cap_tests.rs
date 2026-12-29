// codechi:test zit
use super::socket_pair::{send_and_shut, socket_pair};
use loopback_http::HTTPRequest;
use std::os::fd::AsRawFd;

fn header_block(total_bytes: usize, request_line: &str, extra_headers: &str) -> String {
    let fixed = format!("{request_line}\r\n{extra_headers}X-Pad: \r\n\r\n");
    let pad = "p".repeat(total_bytes.saturating_sub(fixed.len()));
    format!("{request_line}\r\n{extra_headers}X-Pad: {pad}\r\n\r\n")
}

fn read_capped(raw: &str) -> Option<HTTPRequest> {
    let (a, b) = socket_pair();
    send_and_shut(&a, raw.as_bytes());
    HTTPRequest::read(b.as_raw_fd(), 64, HTTPRequest::DEFAULT_MAX_BODY_BYTES)
}

#[test]
fn header_block_at_cap_parses() {
    let raw = header_block(64, "GET /at-cap HTTP/1.1", "");
    assert_eq!(raw.len(), 64);
    let req = read_capped(&raw).expect("a header block equal to the cap is not over the cap");
    assert_eq!(req.method, "GET");
    assert_eq!(req.path, "/at-cap");
}

#[test]
fn header_block_over_cap_rejected() {
    let raw = header_block(65, "GET /over-cap HTTP/1.1", "");
    assert_eq!(raw.len(), 65);
    assert_eq!(read_capped(&raw), None);
}

#[test]
fn body_bytes_sharing_write_do_not_count_toward_cap() {
    let head = header_block(64, "POST /body HTTP/1.1", "Content-Length: 5\r\n");
    assert_eq!(head.len(), 64);
    let req = read_capped(&format!("{head}hello")).expect("body bytes after the terminator are not header bytes");
    assert_eq!(req.body, b"hello");
}

#[test]
fn eof_before_terminator_under_cap_returns_nil() {
    let partial = "GET /partial HTTP/1.1\r\nX-Pad: pp";
    assert!(partial.len() < 64);
    assert_eq!(read_capped(partial), None);
}
