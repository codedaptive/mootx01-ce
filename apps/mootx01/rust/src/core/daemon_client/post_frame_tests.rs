// codechi:test rit
use std::io::{Read, Write};

use super::*;

#[test]
fn post_frame_against_local_echo() {
    // Tiny one-shot HTTP responder.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let handle = std::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let mut buf = [0u8; 1024];
        let _ = s.read(&mut buf);
        let body = br#"{"ok":true}"#;
        let resp = format!(
            "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        s.write_all(resp.as_bytes()).unwrap();
        s.write_all(body).unwrap();
    });
    let (status, body) = post_frame(port, br#"{"jsonrpc":"2.0"}"#).unwrap();
    assert_eq!(status, 200);
    assert_eq!(body, br#"{"ok":true}"#);
    handle.join().unwrap();
}

#[test]
fn forward_read_timeout_is_3600_seconds() {
    assert_eq!(FORWARD_READ_TIMEOUT, Duration::from_secs(3600));
}
