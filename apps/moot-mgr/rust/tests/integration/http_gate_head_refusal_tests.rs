//! Raw-wire request-head parity with LoopbackHTTP.

use crate::http_gate_tests::{assert_heads_get_no_response, started_host};

/// Twin of LoopbackHTTP RequestParseTests.malformedHeaderLinesAreRefused (LoopbackHTTP's S-689 change).
#[test]
fn malformed_header_lines_are_refused() {
    let host = started_host();
    let rows = [
        ("(a) SP", "GET / HTTP/1.1\r\nHost :x\r\n\r\n"),
        ("(a) HTAB", "GET / HTTP/1.1\r\nHost\t:x\r\n\r\n"),
        ("(a) SP HTAB", "GET / HTTP/1.1\r\nHost \t:x\r\n\r\n"),
        ("(b) empty name", "GET / HTTP/1.1\r\n:x\r\n\r\n"),
        ("(c) leading SP", "GET / HTTP/1.1\r\n Host: x\r\n\r\n"),
        ("(c) leading HTAB", "GET / HTTP/1.1\r\n\tHost: x\r\n\r\n"),
        ("(c) continuation", "GET / HTTP/1.1\r\nHost: a\r\n b\r\n\r\n"),
    ];
    assert_heads_get_no_response(host.bound_http_port(), &rows);
}

/// Twin of LoopbackHTTP RequestParseTests.bareCRorLFInHeadIsRefused (LoopbackHTTP's header-line hardening), plus the moot-mgr Origin row.
#[test]
fn bare_cr_or_lf_in_head_is_refused() {
    let host = started_host();
    let port = host.bound_http_port();
    let origin = format!("GET /api/server HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nOrigin: http://127.0.0.1:{port}\n\r\n\r\n");
    let rows = [
        ("VLF-1", "GET / HTTP/1.1\r\nX: a\nHost: evil\r\n\r\n"),
        ("VCR-1", "GET / HTTP/1.1\r\nX: a\rHost: evil\r\n\r\n"),
        ("VLF-2", "GET / HTTP/1.1\nHost: x\r\n\r\n"),
        ("VCR-2", "GET /\r HTTP/1.1\r\n\r\n"),
        ("VLF-3", "GET / HTTP/1.1\r\nX: a\n\r\n\r\n"),
        ("VCR-3", "GET / HTTP/1.1\r\nX: a\r\r\n\r\n"),
        ("moot-mgr Origin bare LF", origin.as_str()),
    ];
    assert_heads_get_no_response(port, &rows);
}

/// Twin inputs of LoopbackHTTP HTTPRequestFieldNameTokenTests.invalidFieldNamesAreRefused (rows V18-1..3) and Swift
/// nonASCIIFieldNamesGetNoReply: each non-ASCII name gets no reply, and the next request is served.
#[test]
fn non_ascii_field_names_get_no_reply() {
    let host = started_host();
    let rows = [
        ("V18-1", "GET / HTTP/1.1\r\n\u{212A}-Id: v\r\n\r\n"),
        ("V18-2", "GET / HTTP/1.1\r\n\u{00C9}Tag: v\r\n\r\n"),
        ("V18-3", "GET / HTTP/1.1\r\nX-\u{0130}D: v\r\n\r\n"),
    ];
    assert_heads_get_no_response(host.bound_http_port(), &rows);
}
