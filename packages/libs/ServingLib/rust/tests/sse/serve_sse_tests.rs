// codechi:test rit
use std::collections::HashMap;
use std::sync::Arc;

use loopback_http::{HTTPRequest, HTTPResponse};
use serving_lib::{serve_sse, ConcurrencyGate};

use super::support::{written, CountingTimer, RecordingSink};

fn sse_request(headers: &[(&str, &str)]) -> HTTPRequest {
    HTTPRequest::new(
        "GET".into(),
        "/api/events".into(),
        String::new(),
        headers.iter().map(|(name, value)| (name.to_string(), value.to_string())).collect(),
        Vec::new(),
        0,
    )
}

fn refusal(status: u16, headers: &[(&str, &str)], body: &str) -> Option<HTTPResponse> {
    Some(HTTPResponse {
        status,
        headers: headers.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect::<HashMap<_, _>>(),
        body: body.as_bytes().to_vec(),
    })
}

struct Row {
    name: &'static str,
    headers: &'static [(&'static str, &'static str)],
    held: usize,
    head_ok: bool,
    ticks: usize,
    reply: Option<HTTPResponse>,
    written: Vec<String>,
    depth_at_wait: Vec<usize>,
    depth_after: usize,
}

#[test]
fn serve_sse_guards_takes_a_slot_streams_and_releases() {
    let json = [("Content-Type", "application/json")];
    let misdirected = refusal(421, &json, r#"{"error":"misdirected_request"}"#);
    let forbidden = refusal(403, &json, r#"{"error":"forbidden_origin"}"#);
    let full = refusal(
        503,
        &[("Content-Type", "application/json"), ("Retry-After", "5")],
        r#"{"error":"sse_capacity_exceeded"}"#,
    );
    let rows = [
        Row { name: "non-loopback Host", headers: &[("host", "attacker.example.com")], held: 0, head_ok: true,
            ticks: 2, reply: misdirected.clone(), written: vec![], depth_at_wait: vec![], depth_after: 0 },
        Row { name: "Host refused before Origin", headers: &[("host", "evil.example"), ("origin", "https://evil.example")],
            held: 0, head_ok: true, ticks: 2, reply: misdirected, written: vec![], depth_at_wait: vec![], depth_after: 0 },
        Row { name: "foreign Origin", headers: &[("host", "127.0.0.1"), ("origin", "https://evil.example")], held: 0,
            head_ok: true, ticks: 2, reply: forbidden, written: vec![], depth_at_wait: vec![], depth_after: 0 },
        Row { name: "SSE gate full", headers: &[], held: 1, head_ok: true, ticks: 2, reply: full,
            written: vec![], depth_at_wait: vec![], depth_after: 1 },
        Row { name: "streams while holding the slot", headers: &[("host", "localhost:8080")], held: 0, head_ok: true,
            ticks: 2, reply: None, written: written(true, 2), depth_at_wait: vec![1, 1, 1], depth_after: 0 },
        Row { name: "head write fails", headers: &[], held: 0, head_ok: false, ticks: 2, reply: None,
            written: written(true, 0), depth_at_wait: vec![], depth_after: 0 },
    ];
    for row in rows {
        let gate = ConcurrencyGate::new(1, 0);
        for _ in 0..row.held {
            assert!(gate.try_acquire(), "row: {}", row.name);
        }
        let mut sink = RecordingSink::new(row.head_ok, usize::MAX);
        let mut timer = CountingTimer::new(row.ticks, Some(Arc::clone(&gate)));
        let reply = serve_sse(&sse_request(row.headers), &gate, &mut sink, &mut timer);
        assert_eq!(reply, row.reply, "row: {}", row.name);
        assert_eq!(sink.written, row.written, "row: {}", row.name);
        assert_eq!(timer.depth_at_wait, row.depth_at_wait, "row: {}", row.name);
        assert_eq!(gate.current_depth(), row.depth_after, "row: {}", row.name);
    }
}
