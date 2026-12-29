// codechi:test zit
use super::socket_pair::{read_all_utf8, socket_pair};
use loopback_http::HTTPResponse;
use std::os::fd::AsRawFd;

#[test]
fn response_send() {
    let (a, b) = socket_pair();
    HTTPResponse::json(200, br#"{"ok":true}"#.to_vec()).send(a.as_raw_fd());
    drop(a);

    let wire = read_all_utf8(&b);
    assert!(wire.starts_with("HTTP/1.1 200 OK\r\n"), "{wire}");
    assert!(wire.contains("Content-Type: application/json\r\n"), "{wire}");
    assert!(wire.contains("Content-Length: 11\r\n"), "{wire}");
    assert!(wire.contains("Connection: close\r\n"), "{wire}");
    assert!(wire.ends_with("\r\n\r\n{\"ok\":true}"), "{wire}");
}
