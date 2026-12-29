// codechi:test zit
use super::socket_pair::{read_all_utf8, socket_pair};
use loopback_http::HTTPResponse;
use std::os::fd::AsRawFd;

#[test]
fn response_not_found() {
    let (a, b) = socket_pair();
    HTTPResponse::not_found().send(a.as_raw_fd());
    drop(a);

    let wire = read_all_utf8(&b);
    assert!(wire.starts_with("HTTP/1.1 404 Not Found\r\n"), "{wire}");
    assert!(wire.contains("Content-Type: application/json\r\n"), "{wire}");
    assert!(wire.contains(r#"{"error":"not_found"}"#), "{wire}");
}
