// codechi:test zit
use super::socket_pair::{read_all_utf8, socket_pair};
use loopback_http::HTTPResponse;
use std::collections::HashMap;
use std::os::fd::AsRawFd;

fn wire_of(status: u16, headers: &[(&str, &str)]) -> String {
    let (a, b) = socket_pair();
    let headers: HashMap<String, String> = headers.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
    HTTPResponse::new(status, headers, "hé".as_bytes().to_vec()).send(a.as_raw_fd());
    drop(a);
    read_all_utf8(&b)
}

#[test]
fn response_wire_order_and_length() {
    let wire = wire_of(201, &[
        ("Content-Type", "text/plain"),
        ("Content-Length", "999"),
        ("X-B", "last"),
        ("Connection", "keep-alive"),
        ("A-First", "first"),
    ]);
    assert_eq!(
        wire,
        "HTTP/1.1 201 Created\r\nContent-Type: text/plain\r\nContent-Length: 3\r\nA-First: first\r\n\
         Connection: keep-alive\r\nX-B: last\r\nConnection: close\r\n\r\nhé"
    );
}

#[test]
fn response_overrides_lowercase_content_length() {
    let wire = wire_of(200, &[("Content-Type", "text/plain"), ("content-length", "999"), ("x-Custom", "value")]);
    assert_eq!(
        wire,
        "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 3\r\nx-Custom: value\r\nConnection: close\r\n\r\nhé"
    );
}

#[test]
fn response_overrides_uppercase_content_length() {
    let wire = wire_of(200, &[("Content-Type", "text/plain"), ("CONTENT-LENGTH", "999")]);
    assert_eq!(wire, "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 3\r\nConnection: close\r\n\r\nhé");
}

#[test]
fn response_overrides_multiple_content_length_casings() {
    let wire = wire_of(200, &[("Content-Type", "text/plain"), ("Content-Length", "999"), ("content-length", "7")]);
    assert_eq!(wire, "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 3\r\nConnection: close\r\n\r\nhé");
}

#[test]
fn asset_values() {
    let response = HTTPResponse::asset("text/css", b"asset".to_vec());
    assert_eq!(response.status, 200);
    assert_eq!(response.headers.get("Content-Type").map(String::as_str), Some("text/css"));
    assert_eq!(response.headers.get("Cache-Control").map(String::as_str), Some("no-store"));
    assert_eq!(response.body, b"asset");
}
