//! `wants_event_stream`: whether a request asks for the SSE live tail. Twin of LoopbackHTTP's
//! HTTPRequest.wantsEventStream.

/// True when the request's Accept header contains `text/event-stream`, or one of its
/// `&`-separated query parameters is exactly `stream=1` (`stream=10` and `xstream=1` are not).
pub(super) fn wants_event_stream(accept: Option<&str>, query: &str) -> bool {
    accept.is_some_and(|accept| accept.contains("text/event-stream"))
        || query.split('&').any(|param| param == "stream=1")
}
