//! `HttpReadApi::serve`: one accepted connection, gated, routed or streamed, then drained.

use std::net::TcpStream;

use super::drain_unread::drain_unread;
use super::read_request::read_request;
use super::request_gate::request_gate;
use super::server::HttpReadApi;
use super::wants_event_stream;
use super::write_response::write_response;
use crate::event_stream::stream_events;

impl HttpReadApi {
    // MARK: - Connection handling

    /// Serve one accepted connection: read the request, apply the request gate,
    /// route it, respond. The gate runs before routing for every method, so a
    /// refused request never reaches a route. A `GET /api/events` that passed the gate
    /// and wants an event stream (`wants_event_stream`) becomes the SSE live tail
    /// (`stream_events`) instead of a routed reply; past the stream cap it is
    /// refused 503 `{"error":"sse_capacity_exceeded"}`.
    ///
    /// A 30-second read timeout is set on the accepted socket before the
    /// request parser runs. This bounds the DoS window where a slow peer
    /// can hold a thread indefinitely by sending bytes one at a time.
    ///
    /// Every connection but a finished stream is drained (`drain_unread`) before it closes.
    /// Unread request bytes would turn the close into a reset that can discard the reply, so
    /// they are read off first. A stream closes without a drain, as the Swift host does.
    pub(super) fn serve(&self, mut stream: TcpStream) {
        // Bound blocking reads: a peer that trickles bytes cannot stall a
        // handler thread longer than this window.
        let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(30)));
        if let Some(request) = read_request(&mut stream) {
            let (status, content_type, body) = match request_gate(&request) {
                Some(refusal) => refusal,
                None if request.method == "GET" && request.path == "/api/events" && wants_event_stream(request.accept.as_deref(), &request.query) => {
                    if stream_events(&mut stream, &self.open_streams, &self.manager, &self.running) {
                        return;
                    }
                    (503, "application/json".to_string(), br#"{"error":"sse_capacity_exceeded"}"#.to_vec())
                }
                None => self.route(&request),
            };
            write_response(&mut stream, status, &content_type, &body);
        }
        drain_unread(&mut stream);
    }
}
