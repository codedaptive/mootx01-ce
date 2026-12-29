// codechi:test zut
//! Unit tests for `has_malformed_head_line`, the request-head line check. The refusals are proved at the wire in
//! tests/integration/http_gate_head_refusal_tests.rs; these rows are mostly heads that must pass.

use super::has_malformed_head_line;

#[test]
fn has_malformed_head_line_flags_bad_lines_only() {
    let rows: [(&str, bool); 10] = [
        ("GET / HTTP/1.1", false),
        ("GET / HTTP/1.1\r\nno colon here", false),
        ("GET / HTTP/1.1\r\nHost: 127.0.0.1:80", false),
        ("GET / HTTP/1.1\r\nHost:\t 127.0.0.1 \t", false),
        ("GET / HTTP/1.1\r\nX-Probe: a b\tc", false),
        ("GET / HTTP/1.1\r\nHost\u{a0}: x", false),
        ("GET / HTTP/1.1\r\nX Probe: x", false),
        ("GET / HTTP/1.1\r\nX: a\nHost: evil", true),
        ("GET / HTTP/1.1\r\nHost: a\r\n b", true),
        ("GET / HTTP/1.1\r\nHost :x", true),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter(|(head, want)| has_malformed_head_line(head) != *want)
        .map(|(head, want)| format!("{head:?}: want {want}"))
        .collect();
    assert!(failures.is_empty(), "has_malformed_head_line rows: {}", failures.join("; "));
}
