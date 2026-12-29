// SO_LINGER needs setsockopt so closing a test client sends a TCP reset.
use std::io::{Read, Write};
use std::net::TcpStream;
use std::os::fd::AsRawFd;
use std::time::{Duration, Instant};

use serde_json::json;
use crate::http_gate_tests as gate;

const HEAD: &str = "HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-cache\r\nConnection: keep-alive\r\n\r\n";

fn open(port: u16, target: &str, extra: &str) -> TcpStream {
    let mut stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
    stream.set_read_timeout(Some(Duration::from_secs(10))).unwrap();
    stream.write_all(format!("GET {target} HTTP/1.1\r\nHost: 127.0.0.1\r\n{extra}\r\n").as_bytes()).unwrap();
    stream
}

fn read_until(stream: &mut TcpStream, end: &[u8]) -> String {
    let mut bytes = Vec::new();
    let mut byte = [0];
    loop {
        match stream.read(&mut byte) {
            Ok(0) => panic!("connection closed before delimiter: {:?}", String::from_utf8_lossy(&bytes)),
            Ok(_) => bytes.push(byte[0]),
            Err(e) => panic!("read before delimiter failed: {e}; bytes {:?}", String::from_utf8_lossy(&bytes)),
        }
        if bytes.ends_with(end) { return String::from_utf8(bytes).unwrap(); }
        assert!(bytes.len() < 65_536, "response too long");
    }
}

#[test]
fn sse_live_tail() {
    let host = gate::started_host();
    let mut stream = open(host.bound_http_port(), "/api/events?stream=1", "");
    assert_eq!(read_until(&mut stream, b"\r\n\r\n"), HEAD);
    host.manager_handle().lock().unwrap().stats_store().unwrap()
        .insert_event("capture", 0, "row-1", "estate-1", 4_102_444_800.0, "dropbox-1").unwrap();
    let frame = read_until(&mut stream, b"\n\n");
    assert_eq!(frame, "data: {\"drawerId\":\"row-1\",\"dropbox\":\"dropbox-1\",\"estate\":\"estate-1\",\"kind\":\"capture\",\"nounType\":0,\"ts\":\"2100-01-01T00:00:00.000Z\"}\n\n");
}

#[test]
fn sse_accept_header_streams() {
    let host = gate::started_host();
    let mut stream = open(host.bound_http_port(), "/api/events", "Accept: text/event-stream\r\n");
    assert_eq!(read_until(&mut stream, b"\r\n\r\n"), HEAD);
}

#[test]
fn sse_stream_param_exact() {
    let host = gate::started_host();
    let raw = gate::request("GET", "/api/events?stream=10", &[("Host", "127.0.0.1")], b"");
    let response = gate::raw_exchange(host.bound_http_port(), &raw);
    let text = String::from_utf8(response.bytes).unwrap();
    let (head, body) = text.split_once("\r\n\r\n").unwrap();
    assert!(head.starts_with("HTTP/1.1 200 OK\r\n"), "{head}");
    assert!(head.to_ascii_lowercase().contains("content-type: application/json"), "{head}");
    assert_eq!(serde_json::from_str::<serde_json::Value>(body).unwrap(), json!({"events":[]}));
}

#[test]
fn t14a_sse_host_is_421_before_upgrade() {
    let host = gate::started_host();
    let raw = gate::request("GET", "/api/events?stream=1", &[("Host", "evil.example.com")], b"");
    let reply = gate::raw_exchange(host.bound_http_port(), &raw);
    let text = String::from_utf8(reply.bytes).unwrap();
    let (head, body) = text.split_once("\r\n\r\n").unwrap();
    assert!(head.starts_with("HTTP/1.1 421 Misdirected Request\r\n"));
    assert!(!head.to_ascii_lowercase().contains("text/event-stream"));
    assert_eq!(body, r#"{"error":"misdirected_request"}"#);
}

#[test]
fn t14b_sse_origin_is_403() {
    let host = gate::started_host();
    let raw = gate::request("GET", "/api/events?stream=1", &[("Host", "127.0.0.1"), ("Origin", "http://evil.example.com")], b"");
    let reply = gate::exchange(host.bound_http_port(), &raw);
    assert_eq!(reply.status_line, "HTTP/1.1 403 Forbidden");
    assert_eq!(reply.body_text(), r#"{"error":"forbidden_origin"}"#);
}

#[test]
fn sse_ninth_stream_is_503() {
    let host = gate::started_host();
    let mut streams = Vec::new();
    for _ in 0..8 {
        let mut stream = open(host.bound_http_port(), "/api/events?stream=1", "");
        assert_eq!(read_until(&mut stream, b"\r\n\r\n"), HEAD);
        streams.push(stream);
    }
    let raw = gate::request("GET", "/api/events?stream=1", &[("Host", "127.0.0.1")], b"");
    let reply = gate::exchange(host.bound_http_port(), &raw);
    assert_eq!(reply.status_line, "HTTP/1.1 503 Service Unavailable");
    assert_eq!(serde_json::from_str::<serde_json::Value>(&reply.body_text()).unwrap(), json!({"error":"sse_capacity_exceeded"}));

    let closed = streams.pop().unwrap();
    let reset = libc::linger { l_onoff: 1, l_linger: 0 };
    // `reset` remains valid for the duration of this synchronous setsockopt call.
    let result = unsafe {
        libc::setsockopt(closed.as_raw_fd(), libc::SOL_SOCKET, libc::SO_LINGER,
            std::ptr::from_ref(&reset).cast(), std::mem::size_of_val(&reset).try_into().unwrap())
    };
    assert_eq!(result, 0, "set SO_LINGER: {}", std::io::Error::last_os_error());
    drop(closed);
    host.manager_handle().lock().unwrap().stats_store().unwrap()
        .insert_event("capture", 0, "row-1", "estate-1", 4_102_444_800.0, "dropbox-1").unwrap();

    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        assert!(Instant::now() < deadline, "closed stream did not release its slot");
        let mut probe = open(host.bound_http_port(), "/api/events?stream=1", "");
        let head = read_until(&mut probe, b"\r\n\r\n");
        if head.starts_with("HTTP/1.1 200 OK\r\n") {
            assert_eq!(head, HEAD);
            break;
        }
        assert!(head.starts_with("HTTP/1.1 503 "), "unexpected response: {head:?}");
        std::thread::yield_now();
    }
}
