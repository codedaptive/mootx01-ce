// codechi:test zut
use super::{parse_reply, request};

#[test]
fn request_names_loopback_host_and_carries_no_origin() {
    let bytes = request(4242, "/manager/setup-window/open", br#"{"challenge":"x"}"#);
    assert_eq!(
        String::from_utf8(bytes).unwrap(),
        "POST /manager/setup-window/open HTTP/1.1\r\nHost: 127.0.0.1:4242\r\nContent-Type: application/json\r\nContent-Length: 17\r\nConnection: close\r\n\r\n{\"challenge\":\"x\"}"
    );
}

#[test]
fn empty_body_sends_zero_length() {
    let text = String::from_utf8(request(1, "/manager/setup-window/challenge", b"")).unwrap();
    assert!(text.contains("\r\nContent-Length: 0\r\n"));
    assert!(text.ends_with("\r\n\r\n"));
}

#[test]
fn reply_status_and_body() {
    let reply = b"HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: 6\r\n\r\n{\"a\":1}";
    assert_eq!(parse_reply(reply), Some((200, b"{\"a\":1}".to_vec())));
}

#[test]
fn no_content_reply_has_empty_body() {
    assert_eq!(parse_reply(b"HTTP/1.1 204 No Content\r\nConnection: close\r\n\r\n"), Some((204, Vec::new())));
}

#[test]
fn reply_without_header_end_or_status_is_refused() {
    assert_eq!(parse_reply(b"HTTP/1.1 200 OK\r\n"), None);
    assert_eq!(parse_reply(b"garbage\r\n\r\n"), None);
    assert_eq!(parse_reply(b"HTTP/1.1 2x0 OK\r\n\r\n"), None);
}
