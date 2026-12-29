// codechi:test zit
use std::collections::HashMap;

use loopback_http::{HTTPReadOutcome, HTTPRequest};

#[test]
fn accepted_heads() {
    let rows: [(&str, &[u8], &str, &str, &str, &[(&str, &str)], i64); 5] = [
        (
            "PH-1",
            b"GET /p?a=1?b=2 HTTP/1.1\r\nX-Thing:   first  \r\nx-THING: \tlast value\t \r\nContent-Length: 005\r\nContent-Length: 5\r\n\r\n",
            "GET",
            "/p",
            "a=1?b=2",
            &[("x-thing", "last value"), ("content-length", "5")],
            5,
        ),
        ("PH-2", b"GET / HTTP/1.1\r\nnocolon\r\nA: b\r\n\r\n", "GET", "/", "", &[("a", "b")], 0),
        (
            "PH-3",
            "GET / HTTP/1.1\r\nHost:\u{0301}x\r\n\r\n".as_bytes(),
            "GET",
            "/",
            "",
            &[("host", "\u{0301}x")],
            0,
        ),
        ("PH-4", b"GET  /x  HTTP/1.1\r\n\r\n", "GET", "/x", "", &[], 0),
        ("PH-5", &b"!GET / HTTP/1.1\r\nnocolon\r\nA: b\r\n\r\n"[1..], "GET", "/", "", &[("a", "b")], 0),
    ];
    for (id, head, method, path, query, headers, content_length) in rows {
        let HTTPReadOutcome::Request(request) = HTTPRequest::parse_head(head) else {
            panic!("{id}: expected request");
        };
        let expected: HashMap<String, String> =
            headers.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect();
        assert_eq!(request.method, method, "{id}");
        assert_eq!(request.path, path, "{id}");
        assert_eq!(request.query, query, "{id}");
        assert_eq!(request.headers, expected, "{id}");
        assert!(request.body.is_empty(), "{id}");
        assert_eq!(request.content_length, content_length, "{id}");
    }
}

#[test]
fn refused_heads() {
    let rows: [(&str, &[u8]); 9] = [
        ("PH-X1", b"GET / HTTP/1.1\r\nA: \xFF\r\n\r\n"),
        ("PH-X2", b"GET / HTTP/1.1\nHost: x\r\n\r\n"),
        ("PH-X3", b"GET / HTTP/1.1\r\nHo\rst: x\r\n\r\n"),
        ("PH-X4", b"GET\r\n\r\n"),
        ("PH-X5", b"GET / HTTP/1.1\r\nA: b\r\n c\r\n\r\n"),
        ("PH-X6", b"GET / HTTP/1.1\r\nHo st: x\r\n\r\n"),
        ("PH-X7", b"POST / HTTP/1.1\r\nContent-Length: -1\r\n\r\n"),
        ("PH-X8", b"POST / HTTP/1.1\r\nContent-Length: 5\r\nContent-Length: 6\r\n\r\n"),
        ("PH-X9", b"GET / HTTP/1.1\r\nHost: x\r\n"),
    ];
    for (id, head) in rows {
        assert_eq!(HTTPRequest::parse_head(head), HTTPReadOutcome::Refused { status: 400 }, "{id}");
    }
}
