use std::sync::Arc;

use loopback_http::{HTTPRequest, HTTPResponse};

use super::{capacity_response, drive_sse_stream, HeartbeatTimer, SseSink};
use crate::{host_guard_response, origin_guard_response, ConcurrencyGate};

pub fn serve_sse(
    req: &HTTPRequest,
    sse_gate: &Arc<ConcurrencyGate>,
    sink: &mut dyn SseSink,
    timer: &mut dyn HeartbeatTimer,
) -> Option<HTTPResponse> {
    if let Some(refusal) = host_guard_response(req).or_else(|| origin_guard_response(req)) {
        return Some(refusal);
    }
    if !sse_gate.try_enqueue() {
        return Some(capacity_response());
    }
    sse_gate.wait_for_slot();
    let _slot = SlotRelease(sse_gate);
    drive_sse_stream(sink, timer);
    None
}

struct SlotRelease<'a>(&'a ConcurrencyGate);

impl Drop for SlotRelease<'_> {
    fn drop(&mut self) {
        self.0.release();
    }
}
