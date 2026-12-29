//! Wire tests for the SP/HTAB-only header whitespace rule (S-672): Host, Origin and
//! Authorization values are trimmed of SP and HTAB only, so a value carrying a Unicode
//! space is refused, and SP/HTAB around a loopback value is accepted. The raw-socket
//! harness (`started_host`, `exchange`, `request`) is in http_gate_tests/support.rs.

use crate::http_gate_tests::{exchange, loopback_host, request, started_host, BODY_403, BODY_421, TOKEN};

#[test]
fn origin_with_unicode_space_is_refused_at_the_wire() {
    let host = started_host();
    let port = host.bound_http_port();
    let host_header = loopback_host(port);
    let origins = [
        format!("\u{00a0}http://127.0.0.1:{port}"),
        format!("http://127.0.0.1:{port}\u{3000}"),
    ];
    let mut failures = Vec::new();
    for origin in origins {
        let raw = request("GET", "/api/server", &[("Host", &host_header), ("Origin", &origin)], b"");
        let reply = exchange(port, &raw);
        if reply.status_line.split_whitespace().nth(1) != Some("403") || reply.body_text() != BODY_403 {
            failures.push(format!("{origin:?}: {}, {}", reply.status_line, reply.body_text()));
        }
    }
    assert!(failures.is_empty(), "Origin rows: {}", failures.join("; "));
}

#[test]
fn host_with_unicode_space_is_refused_at_the_wire() {
    let host = started_host();
    let port = host.bound_http_port();
    let hosts = ["localhost\u{00a0}".to_string(), format!("\u{00a0}127.0.0.1:{port}")];
    let mut failures = Vec::new();
    for host_value in hosts {
        let raw = request("GET", "/api/server", &[("Host", &host_value)], b"");
        let reply = exchange(port, &raw);
        if reply.status_line.split_whitespace().nth(1) != Some("421") || reply.body_text() != BODY_421 {
            failures.push(format!("{host_value:?}: {}, {}", reply.status_line, reply.body_text()));
        }
    }
    assert!(failures.is_empty(), "Host rows: {}", failures.join("; "));
}

#[test]
fn bearer_with_unicode_space_is_refused_at_the_wire() {
    let host = started_host();
    let port = host.bound_http_port();
    let host_header = loopback_host(port);
    let auth = format!("Bearer \u{00a0}{TOKEN}\u{00a0}");
    let raw = request("POST", "/api/control/monitoring/on", &[
        ("Host", &host_header), ("Authorization", &auth), ("Content-Length", "0"),
    ], b"");
    let reply = exchange(port, &raw);
    assert_eq!(reply.status_line.split_whitespace().nth(1), Some("401"));
    assert_eq!(reply.body_text(), r#"{"error":"unauthorized"}"#);
}

#[test]
fn sp_and_htab_around_header_values_are_accepted_at_the_wire() {
    let host = started_host();
    let port = host.bound_http_port();
    let host_header = format!(" 127.0.0.1:{port}\t");
    let origin = format!("\t http://localhost:{port} \t");
    let auth = format!("Bearer {TOKEN} \t");
    let raw = request("POST", "/api/control/monitoring/on", &[
        ("Host", &host_header), ("Origin", &origin),
        ("Authorization", &auth), ("Content-Length", "0"),
    ], b"");
    let reply = exchange(port, &raw);
    assert_eq!(reply.status_line.split_whitespace().nth(1), Some("200"));
}
