//! Before the gate, an invalid Content-Length or differing repeated values get no response.

use crate::http_gate_tests::{
    assert_heads_get_no_response, assert_no_cors, bearer, exchange, started_host, STATUS_200,
};

/// Absent and numerically agreeing lengths let the control verb run without CORS.
/// Twin of Swift `absentOrAgreeingContentLengthRunsTheVerb`.
#[test]
fn absent_or_agreeing_content_length_runs_the_verb() {
    let host = started_host();
    let port = host.bound_http_port();
    let auth = bearer();
    let rows = [
        ("absent", "", ""),
        ("5 then 005", "Content-Length: 5\r\nContent-Length: 005\r\n", "hello"),
    ];
    for (id, lines, body) in rows {
        let raw = format!(
            "POST /api/control/monitoring/on HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: {auth}\r\n{lines}Connection: close\r\n\r\n{body}"
        );
        let reply = exchange(port, raw.as_bytes());
        assert_eq!(reply.status_line, STATUS_200, "{id}: status");
        assert!(reply.body_text().contains("\"ok\":true"), "{id}: body {}", reply.body_text());
        assert_no_cors(id, &reply);
    }
}

/// ContentLength.parse rejects invalid values; RFC 9112 §6.3 rejects differing repeats.
/// Twin of Swift `invalidOrDifferingContentLengthGetsNoReply`: no reply, then service continues.
#[test]
fn invalid_or_differing_content_length_gets_no_reply() {
    let host = started_host();
    let port = host.bound_http_port();
    let auth = bearer();
    let rows = [
        ("CL -5", "Content-Length: -5"),
        ("CL abc", "Content-Length: abc"),
        ("CL 5 then 6", "Content-Length: 5\r\nContent-Length: 6"),
    ].map(|(id, lines)| (id, format!(
        "POST /api/control/monitoring/on HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nAuthorization: {auth}\r\n{lines}\r\n\r\n"
    )));
    let rows: Vec<_> = rows.iter().map(|(id, raw)| (*id, raw.as_str())).collect();
    assert_heads_get_no_response(port, &rows);
}
