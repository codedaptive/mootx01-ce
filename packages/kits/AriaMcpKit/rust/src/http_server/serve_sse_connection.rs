//! [`serve_sse_connection`]: an SSE request on the threaded path.

use std::net::TcpStream;
use std::sync::Arc;

use loopback_http::HTTPRequest;
use serving_lib::{serve_sse, ConcurrencyGate};

use super::drain_unread_body::drain_unread_body;
use super::sleeping_heartbeat_timer::SleepingHeartbeatTimer;
use super::write_serving_response::write_serving_response;
use super::write_sse_sink::WriteSseSink;

/// Serve an SSE request whose normal gate slot is already released: refuse a
/// non-loopback Host (421) or a disallowed Origin (403), take an SSE gate slot
/// (503 when the SSE cap is hit) and hold it for the full stream lifetime.
pub(super) fn serve_sse_connection(
    stream: &mut TcpStream,
    req: &HTTPRequest,
    sse_gate: &Arc<ConcurrencyGate>,
) {
    if let Some(refusal) = serve_sse(req, sse_gate, &mut WriteSseSink(&mut *stream), &mut SleepingHeartbeatTimer) {
        write_serving_response(stream, &refusal);
        if refusal.status == 421 {
            drain_unread_body(stream, req);
        }
    }
}
