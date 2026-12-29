// codechi:test zut
//! Unit tests for `wants_event_stream`: the Accept header, and the exact `stream=1` parameter.

use super::wants_event_stream;

#[test]
fn wants_event_stream_reads_accept_and_exact_stream_param() {
    let rows: [(Option<&str>, &str, bool); 9] = [
        (Some("text/event-stream"), "", true),
        (Some("application/json, text/event-stream"), "", true),
        (Some("application/json"), "", false),
        (None, "stream=1", true),
        (None, "estate=a&stream=1", true),
        (None, "stream=10", false),
        (None, "xstream=1", false),
        (None, "x=stream=1", false),
        (None, "", false),
    ];
    for (accept, query, expected) in rows {
        assert_eq!(wants_event_stream(accept, query), expected, "accept {accept:?} query {query:?}");
    }
}
