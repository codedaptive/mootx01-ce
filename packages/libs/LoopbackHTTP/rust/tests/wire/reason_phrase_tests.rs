// codechi:test zit
use super::socket_pair::{read_all_utf8, socket_pair};
use loopback_http::HTTPResponse;
use std::collections::HashMap;
use std::net::Shutdown;
use std::os::fd::AsRawFd;

#[test]
fn listed_status_phrase() {
    let rows: [(u16, &str); 23] = [
        (200, "OK"), (201, "Created"), (202, "Accepted"), (204, "No Content"),
        (301, "Moved Permanently"), (302, "Found"), (304, "Not Modified"),
        (400, "Bad Request"), (401, "Unauthorized"), (403, "Forbidden"),
        (404, "Not Found"), (405, "Method Not Allowed"), (408, "Request Timeout"),
        (409, "Conflict"), (413, "Payload Too Large"), (415, "Unsupported Media Type"),
        (421, "Misdirected Request"), (429, "Too Many Requests"),
        (500, "Internal Server Error"), (501, "Not Implemented"), (502, "Bad Gateway"),
        (503, "Service Unavailable"), (504, "Gateway Timeout"),
    ];
    for (status, phrase) in rows {
        assert_eq!(HTTPResponse::reason(status), phrase, "status {status}");
    }
}

#[test]
fn unlisted_status_is_unknown() {
    for status in [299, 418, 599, 999] {
        assert_eq!(HTTPResponse::reason(status), "Unknown", "status {status}");
        assert_ne!(HTTPResponse::reason(status), "OK", "status {status}");
    }
}

#[test]
fn status_405_wire_line() {
    let (a, b) = socket_pair();
    HTTPResponse::new(405, HashMap::new(), Vec::new()).send(a.as_raw_fd());
    a.shutdown(Shutdown::Write).expect("shutdown");

    let wire = read_all_utf8(&b);
    assert!(wire.starts_with("HTTP/1.1 405 Method Not Allowed\r\n"), "{wire}");
}
