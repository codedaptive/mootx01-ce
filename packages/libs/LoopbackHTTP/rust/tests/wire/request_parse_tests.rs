// codechi:test zit
use super::socket_pair::{read_request, socket_pair};
use loopback_http::{HTTPRequest, POSIXSocket};
use std::collections::HashMap;
use std::net::Shutdown;
use std::os::fd::AsRawFd;

#[test]
fn malformed_request_line() {
    assert_eq!(read_request(b"\r\n\r\n"), None);
}

#[test]
fn normalized_headers_and_first_query_separator() {
    let request = read_request(
        b"GET /p?a=1?b=2 HTTP/1.1\r\nX-Thing:   first  \r\nx-THING: \tlast value\t \r\nAnother:  value  \r\n\r\n",
    )
    .expect("request");
    assert_eq!(request.path, "/p");
    assert_eq!(request.query, "a=1?b=2");
    let expected = HashMap::from([("x-thing".to_string(), "last value".to_string()), ("another".into(), "value".into())]);
    assert_eq!(request.headers, expected);
}

#[test]
fn head_splits_on_unicode_scalars() {
    let rows: [(&str, &str, &str, &str, &str, Option<(&str, &str)>); 4] = [
        ("V20-1", "GET / HTTP/1.1\r\nHost:\u{0301}evil.example.com\r\n\r\n", "GET", "/", "", Some(("host", "\u{0301}evil.example.com"))),
        ("V20-2", "GET / HTTP/1.1\r\nHost: \u{0301}evil.example.com\r\n\r\n", "GET", "/", "", Some(("host", "\u{0301}evil.example.com"))),
        ("V20-3", "GET \u{0301}/x HTTP/1.1\r\n\r\n", "GET", "\u{0301}/x", "", None),
        ("V20-4", "GET /p?\u{0301}a=1 HTTP/1.1\r\n\r\n", "GET", "/p", "\u{0301}a=1", None),
    ];
    for (id, raw, method, path, query, header) in rows {
        let request = read_request(raw.as_bytes()).unwrap_or_else(|| panic!("{id}: expected request"));
        assert_eq!(request.method, method, "{id}");
        assert_eq!(request.path, path, "{id}");
        assert_eq!(request.query, query, "{id}");
        let expected: HashMap<String, String> = header.map(|(n, v)| (n.to_string(), v.to_string())).into_iter().collect();
        assert_eq!(request.headers, expected, "{id}");
    }
}

#[test]
fn bare_cr_or_lf_in_head_is_refused() {
    let rows = [
        ("VLF-1", "GET / HTTP/1.1\r\nX: a\nHost: evil\r\n\r\n"),
        ("VCR-1", "GET / HTTP/1.1\r\nX: a\rHost: evil\r\n\r\n"),
        ("VLF-2", "GET / HTTP/1.1\nHost: x\r\n\r\n"),
        ("VCR-2", "GET /\r HTTP/1.1\r\n\r\n"),
        ("VLF-3", "GET / HTTP/1.1\r\nX: a\n\r\n\r\n"),
        ("VCR-3", "GET / HTTP/1.1\r\nX: a\r\r\n\r\n"),
    ];
    for (id, raw) in rows {
        assert_eq!(read_request(raw.as_bytes()), None, "{id}");
    }
}

#[test]
fn malformed_header_lines_are_refused() {
    let rows = [
        "GET / HTTP/1.1\r\nHost :x\r\n\r\n",
        "GET / HTTP/1.1\r\nHost\t:x\r\n\r\n",
        "GET / HTTP/1.1\r\nHost \t:x\r\n\r\n",
        "GET / HTTP/1.1\r\n:x\r\n\r\n",
        "GET / HTTP/1.1\r\n Host: x\r\n\r\n",
        "GET / HTTP/1.1\r\n\tHost: x\r\n\r\n",
        "GET / HTTP/1.1\r\nHost: a\r\n b\r\n\r\n",
    ];
    for raw in rows {
        assert_eq!(read_request(raw.as_bytes()), None, "{raw:?}");
    }
}

#[test]
fn header_values_trim_sp_and_htab_only() {
    let request = read_request("GET / HTTP/1.1\r\nX-Pad:  \t\u{00A0}v\u{3000}\t \r\n\r\n".as_bytes()).expect("request");
    assert_eq!(request.headers.get("x-pad").map(String::as_str), Some("\u{00A0}v\u{3000}"));
}

#[test]
fn unannounced_body_is_empty() {
    for length_header in ["", "Content-Length: 0\r\n"] {
        let raw = format!("POST / HTTP/1.1\r\n{length_header}\r\nextra");
        let request = read_request(raw.as_bytes()).expect("request");
        assert!(request.body.is_empty(), "{length_header:?}");
    }
}

#[test]
fn default_header_cap() {
    let prefix = "GET / HTTP/1.1\r\nX-Pad: ";
    let suffix = "\r\n\r\n";
    for (size, accepted) in [(65_536, true), (65_537, false)] {
        let raw = format!("{prefix}{}{suffix}", "p".repeat(size - prefix.len() - suffix.len()));
        assert_eq!(raw.len(), size);
        let request = read_request(raw.as_bytes());
        assert_eq!(request.map(|r| r.path), accepted.then(|| "/".to_string()), "{size}");
    }
}

#[test]
fn default_body_cap() {
    let raw = format!("POST / HTTP/1.1\r\nContent-Length: 65537\r\n\r\n{}", "x".repeat(65_537));
    let request = read_request(raw.as_bytes()).expect("request");
    assert_eq!(request.body, vec![120u8; 65_536]);
    assert_eq!(request.content_length, 65_537);
    assert!(request.is_body_truncated());
}

#[test]
fn recv_error_and_eof() {
    assert_eq!(POSIXSocket::recv(-1, 1), None);
    let (a, b) = socket_pair();
    a.shutdown(Shutdown::Write).expect("shutdown");
    assert_eq!(POSIXSocket::recv(b.as_raw_fd(), 1), Some(vec![]));
}

#[test]
fn missing_convenience_headers() {
    let absent = HTTPRequest::new("GET".into(), "/".into(), String::new(), HashMap::new(), Vec::new(), 0);
    let basic_headers = HashMap::from([("authorization".to_string(), "Basic abc".to_string())]);
    let basic = HTTPRequest::new("GET".into(), "/".into(), String::new(), basic_headers, Vec::new(), 0);
    assert_eq!(absent.bearer_token(), None);
    assert_eq!(absent.origin(), None);
    assert_eq!(basic.bearer_token(), None);
}
