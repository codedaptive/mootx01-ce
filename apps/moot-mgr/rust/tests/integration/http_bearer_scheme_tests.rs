use crate::http_gate_tests::{exchange, loopback_host, request, started_host, TOKEN};

#[test]
fn bearer_scheme_is_case_insensitive_at_the_wire() {
    let host = started_host();
    let port = host.bound_http_port();
    let host_header = loopback_host(port);
    let mut failures = Vec::new();
    for scheme in ["Bearer", "bearer", "BEARER", "bEaReR"] {
        let auth = format!("{scheme} {TOKEN}");
        let raw = request("POST", "/api/control/monitoring/on", &[
            ("Host", &host_header), ("Content-Length", "0"), ("Authorization", &auth),
        ], b"");
        let reply = exchange(port, &raw);
        if reply.status_line.split_whitespace().nth(1) != Some("200") {
            failures.push(format!("{scheme:?}: {}, {}", reply.status_line, reply.body_text()));
        }
    }
    assert!(failures.is_empty(), "Bearer scheme rows: {}", failures.join("; "));
}

#[test]
fn bearer_scheme_needs_space_separator() {
    let host = started_host();
    let port = host.bound_http_port();
    let host_header = loopback_host(port);
    let auth = format!("Bearer\t{TOKEN}");
    let raw = request("POST", "/api/control/monitoring/on", &[
        ("Host", &host_header), ("Content-Length", "0"), ("Authorization", &auth),
    ], b"");
    let reply = exchange(port, &raw);
    assert_eq!(reply.status_line.split_whitespace().nth(1), Some("401"));
    assert_eq!(reply.body_text(), r#"{"error":"unauthorized"}"#);
}
