use crate::http_gate_tests::{assert_heads_get_no_response, exchange, loopback_host, request, started_host};

/// Twin of Swift nonTokenHeaderNameGetsNoReplyAtTheWire.
#[test]
fn non_token_header_name_gets_no_reply_at_the_wire() {
    let host = started_host();
    let port = host.bound_http_port();
    let host_header = loopback_host(port);
    let rows = [
        ("Host\u{00a0}", "evil.example.com"),
        ("X\u{00a0}Probe", "1"),
        ("X(Probe)", "1"),
        ("X@Probe", "1"),
        ("X/Probe", "1"),
        ("X\"Probe", "1"),
    ];
    let heads: Vec<_> = rows.iter().map(|&(name, value)| {
        (name, String::from_utf8(request("GET", "/api/server", &[("Host", &host_header), (name, value)], b"")).unwrap())
    }).collect();
    let heads: Vec<_> = heads.iter().map(|(name, raw)| (*name, raw.as_str())).collect();
    assert_heads_get_no_response(port, &heads);
}

/// Twin of Swift nonTokenHeaderNameWithForeignHostGetsNoReply.
#[test]
fn non_token_header_name_with_foreign_host_gets_no_reply() {
    let host = started_host();
    let raw = String::from_utf8(request("GET", "/api/server", &[("Host", "evil.example.com"), ("X(Probe)", "1")], b"")).unwrap();
    assert_heads_get_no_response(host.bound_http_port(), &[("foreign Host", raw.as_str())]);
}

#[test]
fn token_header_name_is_accepted_at_the_wire() {
    let host = started_host();
    let port = host.bound_http_port();
    let host_header = loopback_host(port);
    let raw = request("GET", "/api/server", &[("Host", &host_header), ("X-!#$%&'*+.^_`|~9", "1")], b"");
    let reply = exchange(port, &raw);
    assert_eq!(reply.status_line.split_whitespace().nth(1), Some("200"));
}
