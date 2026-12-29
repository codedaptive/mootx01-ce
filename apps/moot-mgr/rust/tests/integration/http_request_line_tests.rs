use crate::http_gate_tests::{exchange, loopback_host, started_host};

#[test]
fn request_line_splits_on_space_only_at_the_wire() {
    let host = started_host();
    let port = host.bound_http_port();
    let mut failures = Vec::new();
    for separator in ["\t", "\u{0b}", "\u{0c}", "\u{a0}"] {
        let raw = format!(
            "GET{separator}/api/server HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
            loopback_host(port)
        );
        let reply = exchange(port, raw.as_bytes());
        if reply.status_line.split_whitespace().nth(1) != Some("404") {
            failures.push(format!("{separator:?}: {}", reply.status_line));
        }
    }
    assert!(failures.is_empty(), "request-line separator rows: {}", failures.join("; "));
}

#[test]
fn request_line_run_of_spaces_is_one_separator() {
    let host = started_host();
    let port = host.bound_http_port();
    let raw = format!(
        "GET  /api/server HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
        loopback_host(port)
    );
    let reply = exchange(port, raw.as_bytes());
    assert_eq!(reply.status_line.split_whitespace().nth(1), Some("200"));
}
