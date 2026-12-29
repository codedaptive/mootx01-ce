// codechi:test zit
use super::socket_pair::{outcome_label, read_outcome, INVALID_UTF8_HEAD};
use loopback_http::{HTTPReadOutcome, HTTPRequest};

#[test]
fn outcome_kind() {
    let rows: [(&str, &[u8], usize, &str); 21] = [
        ("RO-1", b"GET / HTTP/1.1\r\n\r\n", 65536, "request"),
        ("RO-2", b"POST / HTTP/1.1\r\nContent-Length: 0\r\n\r\n", 65536, "request"),
        ("RO-3", b"POST / HTTP/1.1\r\nContent-Length: 5\r\nContent-Length: 5\r\n\r\nhello", 65536, "request"),
        ("RO-4", b"POST / HTTP/1.1\r\nContent-Length: 5\r\nContent-Length: 005\r\n\r\nhello", 65536, "request"),
        ("RO-5", b"POST / HTTP/1.1\r\nContent-Length: -1\r\n\r\n", 65536, "refused(400)"),
        ("RO-6", b"POST / HTTP/1.1\r\nContent-Length: +5\r\n\r\n", 65536, "refused(400)"),
        ("RO-7", b"POST / HTTP/1.1\r\nContent-Length: abc\r\n\r\n", 65536, "refused(400)"),
        ("RO-8", b"POST / HTTP/1.1\r\nContent-Length: \r\n\r\n", 65536, "refused(400)"),
        ("RO-9", b"POST / HTTP/1.1\r\nContent-Length: 5 5\r\n\r\n", 65536, "refused(400)"),
        ("RO-10", b"POST / HTTP/1.1\r\nContent-Length: 9223372036854775808\r\n\r\n", 65536, "refused(400)"),
        ("RO-11", "POST / HTTP/1.1\r\nContent-Length: \u{00A0}5\r\n\r\n".as_bytes(), 65536, "refused(400)"),
        ("RO-12", b"POST / HTTP/1.1\r\nContent-Length: 5\r\nContent-Length: 6\r\n\r\nhello!", 65536, "refused(400)"),
        ("RO-13", b"GET\r\n\r\n", 65536, "refused(400)"),
        ("RO-14", b"GET / HTTP/1.1\r\n folded: x\r\n\r\n", 65536, "refused(400)"),
        ("RO-15", b"GET / HTTP/1.1\r\nHo st: x\r\n\r\n", 65536, "refused(400)"),
        ("RO-16", b"GET / HTTP/1.1\nHost: x\r\n\r\n", 65536, "refused(400)"),
        ("RO-17", b"GET / HTTP/1.1\rHost: x\r\n\r\n", 65536, "refused(400)"),
        ("RO-18", INVALID_UTF8_HEAD, 65536, "refused(400)"),
        ("RO-19", b"", 65536, "closed"),
        ("RO-20", b"GET / HTTP/1.1\r\nHost: x", 65536, "closed"),
        ("RO-21", b"GET / HTTP/1.1\r\n\r\n", 8, "closed"),
    ];
    for (id, raw, max_header_bytes, expected) in rows {
        assert_eq!(outcome_label(&read_outcome(raw, max_header_bytes)), expected, "{id}");
    }
}

#[test]
fn accepted_request_fields() {
    let rows: [(&str, &str, i64, &str); 3] = [
        ("RO-1", "GET / HTTP/1.1\r\n\r\n", 0, ""),
        ("RO-3", "POST / HTTP/1.1\r\nContent-Length: 5\r\nContent-Length: 5\r\n\r\nhello", 5, "hello"),
        ("RO-4", "POST / HTTP/1.1\r\nContent-Length: 5\r\nContent-Length: 005\r\n\r\nhello", 5, "hello"),
    ];
    for (id, raw, length, body) in rows {
        let HTTPReadOutcome::Request(request) = read_outcome(raw.as_bytes(), HTTPRequest::DEFAULT_MAX_HEADER_BYTES) else {
            panic!("{id}: expected request");
        };
        assert_eq!(request.content_length, length, "{id}");
        assert_eq!(request.body, body.as_bytes(), "{id}");
    }
}
