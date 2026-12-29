// codechi:test zit
use std::collections::HashMap;

use loopback_http::HTTPRequest;

fn req(query: &str, accept_event_stream: bool) -> HTTPRequest {
    let mut headers = HashMap::new();
    if accept_event_stream {
        headers.insert("accept".to_string(), "text/event-stream".to_string());
    }
    HTTPRequest::new(
        "GET".to_string(),
        "/api/events".to_string(),
        query.to_string(),
        headers,
        Vec::new(),
        0,
    )
}

#[test]
fn exact_stream_param_returns_true() {
    assert!(req("stream=1", false).wants_event_stream(), "stream=1 must activate SSE");
}

#[test]
fn stream_param_among_others_returns_true() {
    assert!(req("foo=bar&stream=1&baz=qux", false).wants_event_stream());
}

#[test]
fn stream_param_last_returns_true() {
    assert!(req("foo=bar&stream=1", false).wants_event_stream());
}

#[test]
fn stream_param_first_returns_true() {
    assert!(req("stream=1&foo=bar", false).wants_event_stream());
}

#[test]
fn accept_header_returns_true() {
    assert!(req("", true).wants_event_stream());
}

#[test]
fn stream_equals_ten_returns_false() {
    assert!(!req("stream=10", false).wants_event_stream());
}

#[test]
fn prefixed_stream_param_returns_false() {
    assert!(!req("mystream=1", false).wants_event_stream());
}

#[test]
fn xstream_param_returns_false() {
    assert!(!req("xstream=1", false).wants_event_stream());
}

#[test]
fn empty_query_returns_false() {
    assert!(!req("", false).wants_event_stream());
}

#[test]
fn unrelated_params_returns_false() {
    assert!(!req("format=json&limit=10", false).wants_event_stream());
}
