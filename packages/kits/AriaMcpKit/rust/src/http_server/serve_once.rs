//! [`serve_once`]: one connection served on the caller's thread, with
//! `serve_stream`, the request path only it calls.

use std::net::{TcpListener, TcpStream};

use serving_lib::ConcurrencyGate;

use super::drain_unread_body::drain_unread_body;
use super::read_request::read_request;
use super::record_response_counters::record_response_counters;
use super::route::route;
use super::serve_sse_connection::serve_sse_connection;
use super::write_http_response::write_http_response;
use crate::dispatcher::Dispatcher;
use observer_sink::StatsStore;

/// Used by tests to drive single connections deterministically. Does NOT
/// update inflight/latency/gate counters — only rpc/4xx/5xx are incremented
/// (via `serve_stream`). This matches the test expectation that counter state
/// remains predictable without the async complexity of the threaded path.
pub fn serve_once(
    listener: &TcpListener,
    dispatcher: &Dispatcher,
    max_body_bytes: usize,
    stats_store: Option<&StatsStore>,
) {
    match listener.accept() {
        Ok((mut stream, _)) => serve_stream(&mut stream, dispatcher, max_body_bytes, stats_store),
        Err(e) => eprintln!("aria-mcp: accept error: {e}"),
    }
}

fn serve_stream(
    stream: &mut TcpStream,
    dispatcher: &Dispatcher,
    max_body_bytes: usize,
    stats_store: Option<&StatsStore>,
) {
    let request = match read_request(stream, max_body_bytes) {
        Some(r) => r,
        None => return,
    };
    if request.method == "GET" && request.path == "/api/events" && request.wants_event_stream() {
        serve_sse_connection(stream, &request, &ConcurrencyGate::new(1, 0));
        return;
    }

    let (status, body) = route(&request, dispatcher, stats_store);

    record_response_counters(status);

    write_http_response(stream, status, &body);
    if status == 421 {
        drain_unread_body(stream, &request);
    }
}
