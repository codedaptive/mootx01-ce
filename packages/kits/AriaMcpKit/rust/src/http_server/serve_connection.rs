//! [`serve_connection`]: one admitted connection on its worker thread, with the
//! latency and high-water-mark helpers only it calls.

use std::net::TcpStream;
use std::sync::atomic::Ordering;
use std::time::Instant;

use super::connection_context::ConnectionContext;
use super::defer_on_drop::defer_on_drop;
use super::drain_unread_body::drain_unread_body;
use super::read_request::read_request;
use super::record_response_counters::record_response_counters;
use super::route::route;
use super::serve_sse_connection::serve_sse_connection;
use super::write_http_response::write_http_response;
use super::{
    GLOBAL_INFLIGHT_COUNTER, GLOBAL_INFLIGHT_HWM, GLOBAL_LATENCY_FAST, GLOBAL_LATENCY_MID, GLOBAL_LATENCY_NS_TOTAL,
    GLOBAL_LATENCY_SLOW,
};

/// Record one request's service latency into the cumulative total and the
/// appropriate fast/mid/slow bucket.
fn record_latency_ns(ns: u64) {
    GLOBAL_LATENCY_NS_TOTAL.fetch_add(ns as i64, Ordering::Relaxed);
    // Inclusive upper bounds prevent off-by-one gaps between buckets.
    match ns {
        0..=999_999 => {
            GLOBAL_LATENCY_FAST.fetch_add(1, Ordering::Relaxed);
        }
        1_000_000..=49_999_999 => {
            GLOBAL_LATENCY_MID.fetch_add(1, Ordering::Relaxed);
        }
        _ => {
            GLOBAL_LATENCY_SLOW.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// Update the in-flight high-water mark if `current` exceeds the stored value.
/// Compare-exchange loop so concurrent updaters converge on the true max.
fn update_inflight_hwm(current: usize) {
    let mut stored = GLOBAL_INFLIGHT_HWM.load(Ordering::Relaxed);
    while current > stored {
        match GLOBAL_INFLIGHT_HWM.compare_exchange_weak(
            stored,
            current,
            Ordering::Relaxed,
            Ordering::Relaxed,
        ) {
            Ok(_) => break,
            Err(new_stored) => stored = new_stored,
        }
    }
}

/// Serve one admitted connection on its worker thread: wait for a gate slot,
/// read the request, then either serve an SSE stream or route the request and
/// write the response.
pub(super) fn serve_connection(mut stream: TcpStream, context: ConnectionContext) {
    // Phase 2 (worker thread): wait_for_slot() is the Condvar wait
    // that enforces max_concurrent. Runs on the worker thread, not the
    // accept thread — the accept loop is already back at the top.
    context.gate.wait_for_slot();

    let in_flight = GLOBAL_INFLIGHT_COUNTER.fetch_add(1, Ordering::Relaxed) + 1;
    update_inflight_hwm(in_flight);
    let start = Instant::now();

    // Read the request bytes BEFORE taking the dispatch gate and BEFORE
    // the SSE check. A slow client holds the TCP socket open while
    // writing its request; reading here — outside the Mutex — means a
    // slow sender cannot block other connections from being dispatched.
    let request = read_request(&mut stream, context.max_body_bytes);

    // SSE two-gate protocol: an SSE connection releases its normal gate slot
    // at once, before the long-lived stream, so normal POST / JSON-RPC traffic
    // is never blocked by idle SSE clients; `serve_sse_connection` then takes
    // the SSE gate slot.
    if let Some(ref req) = request {
        if req.method == "GET" && req.path == "/api/events" && req.wants_event_stream() {
            GLOBAL_INFLIGHT_COUNTER.fetch_sub(1, Ordering::Relaxed);
            context.gate.release();
            let elapsed_ns = start.elapsed().as_nanos() as u64;
            record_latency_ns(elapsed_ns);
            serve_sse_connection(&mut stream, req, &context.sse_gate);
            return;
        }
    }

    // Normal request/response path. The gate guard holds the normal
    // slot for the duration of the dispatch and write; released on drop.
    // MUST be bound to a named variable (see `defer_on_drop`).
    let _gate_guard = defer_on_drop(|| {
        GLOBAL_INFLIGHT_COUNTER.fetch_sub(1, Ordering::Relaxed);
        context.gate.release();
        let elapsed_ns = start.elapsed().as_nanos() as u64;
        record_latency_ns(elapsed_ns);
    });

    let dispatch_turn = context.dispatch_gate.lock().unwrap();
    if let Some(req) = request {
        let (status, body) = route(&req, &context.dispatcher, context.stats_store.as_deref());

        // Release the dispatch gate before writing the response —
        // the gate scope is strictly request-parse → route → done,
        // with no I/O holding the mutex.
        drop(dispatch_turn);

        record_response_counters(status);
        write_http_response(&mut stream, status, &body);
        if status == 421 {
            drain_unread_body(&mut stream, &req);
        }
    }
    // If read_request returned None (malformed/truncated headers) the
    // connection is dropped silently — no response written, consistent
    // with the serve_stream behavior.
}
